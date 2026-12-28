/* Asteroid supervisor v2.3 nostdlib — Galaxy S3 mini GT-I8190.
   v1.1 VIVIO: LED lento constante, sin loop, pantalla negra.
   Eso es el bucle post-exec-fallo de v1.1 (1 Hz): PID1 nostdlib
   ejecuta, pero exec /init.orig volvio con error y el fb no pinto
   (write() sin unblank/mmap/pan en el MCDE de STE, y /dev/graphics
   podia no existir para el mknod).
   v1.2: monta proc/sys, SELinux permisivo antes de exec, fb por
   mmap+FBIOBLANK+PAN en ambas paginas segun bpp real, texto ETAPA,
   y errno codificado en LED: N parpadeos rapidos = errno N, pausa.
   Latido normal = doble parpadeo cada 2 s (distinto del errno). */
typedef unsigned int u32;
static long sys3(long n,long a,long b,long c){
  register long r0 __asm__("r0")=a; register long r1 __asm__("r1")=b;
  register long r2 __asm__("r2")=c; register long r7 __asm__("r7")=n;
  __asm__ volatile("svc 0":"+r"(r0):"r"(r1),"r"(r2),"r"(r7):"memory");
  return r0;
}
static long sys5(long n,long a,long b,long c,long d,long e){
  register long r0 __asm__("r0")=a; register long r1 __asm__("r1")=b;
  register long r2 __asm__("r2")=c; register long r3 __asm__("r3")=d;
  register long r4 __asm__("r4")=e; register long r7 __asm__("r7")=n;
  __asm__ volatile("svc 0":"+r"(r0):"r"(r1),"r"(r2),"r"(r3),"r"(r4),"r"(r7):"memory");
  return r0;
}
static long sys6(long n,long a,long b,long c,long d,long e,long f){
  register long r0 __asm__("r0")=a; register long r1 __asm__("r1")=b;
  register long r2 __asm__("r2")=c; register long r3 __asm__("r3")=d;
  register long r4 __asm__("r4")=e; register long r5 __asm__("r5")=f;
  register long r7 __asm__("r7")=n;
  __asm__ volatile("svc 0":"+r"(r0):"r"(r1),"r"(r2),"r"(r3),"r"(r4),"r"(r5),"r"(r7):"memory");
  return r0;
}
/* ARM EABI: write4 open5 close6 execve11 mknod14 mount21 umount2 52
   ioctl54 mkdir39 nanosleep162 mmap2 192 */
static int slen(const char*s){int i=0;while(s[i])i++;return i;}
static void wr(const char*p,const char*s){
  long fd=sys3(5,(long)p,1,0); if(fd<0)return;
  sys3(4,fd,(long)s,slen(s)); sys3(6,fd,0,0);
}
static void klog(const char*s){wr("/dev/kmsg",s);}
static void msleep(long ms){ long ts[2]={ms/1000,(ms%1000)*1000000L}; sys3(162,(long)ts,0,0); }
static void led(int on){
  const char*v=on?"255":"0";
  wr("/sys/class/leds/button-backlight/brightness",v);
  wr("/sys/class/leds/touchkey/brightness",v);
  wr("/sys/class/sec/sec_touchkey/brightness",v);
}
/* errno en LED: N destellos de 150ms, pausa 2s. Repetir. */
static void led_errno(long e){
  if(e<0)e=-e; if(e==0)e=99; if(e>40)e=40;
  for(;;){
    for(long i=0;i<e;i++){ led(1); msleep(150); led(0); msleep(150); }
    msleep(2000);
  }
}
static void node(const char*p,long major,long minor){
  long dev=(minor&0xff)|(major<<8)|((minor&~0xffL)<<12);
  sys3(14,(long)p,020666,dev); /* S_IFCHR: fb, kmsg, console */
}
/* v2.2 CAUSA CACHE: v2.0/v2.1 creaban mmcblk0p23 con node()
   (020666 = caracter). mount de un nodo caracter 179:23 falla
   (ENOTBLK/ENODEV) aunque p23 sea cache ext4 correcta, y la SD
   igual: por eso no habia log SD. Bloque = 060666 S_IFBLK.
   unlink antes: si el ramdisk trae un nodo de otro tipo, fuera. */
static void node_blk(const char*p,long major,long minor){
  long dev=(minor&0xff)|(major<<8)|((minor&~0xffL)<<12);
  sys3(10,(long)p,0,0); /* unlink */
  sys3(14,(long)p,060666,dev);
}
/* fb_var_screeninfo: xres0 yres4 xresv8 yresv12 xoff16 yoff20 bpp24
   grayscale28 ... activate at 88 (tras 4 bitfields de 12 + nonstd) */
static u32 var[40]; static u32 fix[20];
static unsigned char *fbmem; static long fbfd=-1, fb_errno=0; static u32 fb_stride=0, fb_len=0;
static void px(int x,int y,u32 c){
  u32 w=var[0],h=var[1],bpp=var[6],stride=fb_stride;
  if(x<0||y<0||(u32)x>=w||(u32)y>=h*2)return;
  long off=(long)y*stride+x*(bpp/8); if(off+(bpp/8)>(long)fb_len)return; unsigned char*p=fbmem+off;
  if(bpp==16){ u32 v=((c>>19)&31)<<11|((c>>10)&63)<<5|((c>>3)&31);
    p[0]=v&255;p[1]=v>>8; }
  else if(bpp==24){ p[0]=c&255;p[1]=(c>>8)&255;p[2]=(c>>16)&255; }
  else { p[0]=c&255;p[1]=(c>>8)&255;p[2]=(c>>16)&255;p[3]=255; }
}
static void fill(u32 c){
  for(u32 y=0;y<var[1]*2;y++)for(u32 x=0;x<var[0];x++)px(x,y,c);
}
/* Fuente 5x7 minima: E T A P 0-9 espacio, columnas LSB arriba */
static const unsigned char font[][5]={
 {0x7E,0x09,0x09,0x09,0x7E}, /* A */
 {0x3E,0x41,0x41,0x41,0x22}, /* C */
 {0x7F,0x41,0x41,0x22,0x1C}, /* D */
 {0x7F,0x49,0x49,0x49,0x41}, /* E */
 {0x00,0x41,0x7F,0x41,0x00}, /* I */
 {0x7F,0x02,0x0C,0x02,0x7F}, /* M */
 {0x3E,0x41,0x41,0x41,0x3E}, /* O */
 {0x7F,0x09,0x09,0x09,0x06}, /* P */
 {0x7F,0x09,0x19,0x29,0x46}, /* R */
 {0x46,0x49,0x49,0x49,0x31}, /* S */
 {0x01,0x01,0x7F,0x01,0x01}, /* T */
 {0x63,0x14,0x08,0x14,0x63}, /* X */
 {0x7F,0x49,0x49,0x49,0x36}, /* B */
 {0x7F,0x09,0x09,0x09,0x01}, /* F */
 {0x3E,0x41,0x49,0x49,0x7A}, /* G */
 {0x7F,0x08,0x08,0x08,0x7F}, /* H */
 {0x7F,0x40,0x40,0x40,0x40}, /* L */
 {0x7F,0x02,0x0C,0x10,0x7F}, /* N */
 {0x3F,0x40,0x40,0x40,0x3F}, /* U */
 {0x1F,0x20,0x40,0x20,0x1F}, /* V */
 {0x3F,0x40,0x38,0x40,0x3F}, /* W */
 {0x07,0x08,0x70,0x08,0x07}, /* Y */
 {0x61,0x51,0x49,0x45,0x43}, /* Z */
 {0x3E,0x51,0x49,0x45,0x3E}, /* 0 */
 {0x00,0x42,0x7F,0x40,0x00}, /* 1 */
 {0x42,0x61,0x51,0x49,0x46}, /* 2 */
 {0x21,0x41,0x45,0x4B,0x31}, /* 3 */
 {0x18,0x14,0x12,0x7F,0x10}, /* 4 */
 {0x27,0x45,0x45,0x45,0x39}, /* 5 */
 {0x3C,0x4A,0x49,0x49,0x30}, /* 6 */
 {0x01,0x71,0x09,0x05,0x03}, /* 7 */
 {0x36,0x49,0x49,0x49,0x36}, /* 8 */
 {0x06,0x49,0x49,0x29,0x1E}, /* 9 */
 {0,0,0,0,0}};               /* espacio */
static int glyph(char ch){
  const char*abc="ACDEIMOPRSTXBFGHLNUVWYZ";
  for(int i=0;abc[i];i++)if(ch==abc[i])return i;
  if(ch>='0'&&ch<='9')return 23+ch-'0'; return 33;
}
static void text(int x0,int y0,int sc,const char*s,u32 c){
  for(int i=0;s[i];i++){
    const unsigned char*g=font[glyph(s[i])];
    for(int cx=0;cx<5;cx++)for(int cy=0;cy<7;cy++)
      if(g[cx]>>cy&1)
        for(int dx=0;dx<sc;dx++)for(int dy=0;dy<sc;dy++)
          px(x0+i*6*sc+cx*sc+dx,y0+cy*sc+dy,c);
  }
}
static int fb_init(void){
  sys3(39,(long)"/dev/graphics",0755,0);
  node("/dev/graphics/fb0",29,0); node("/dev/fb0",29,0);
  fbfd=sys3(5,(long)"/dev/graphics/fb0",2,0);
  if(fbfd<0)fbfd=sys3(5,(long)"/dev/fb0",2,0);
  if(fbfd<0){ fb_errno=fbfd; return 0; }
  sys3(54,fbfd,0x4611,0);              /* FBIOBLANK, unblank */
  wr("/sys/class/graphics/fb0/blank","0");
  wr("/sys/class/backlight/panel/brightness","255");
  wr("/sys/class/backlight/lcd-backlight/brightness","255");
  wr("/sys/class/leds/lcd-backlight/brightness","255");
  if(sys3(54,fbfd,0x4600,(long)var)<0){ fb_errno=-5; return 0; }
  sys3(54,fbfd,0x4602,(long)fix);      /* FBIOGET_FSCREENINFO */
  var[21]=0;                           /* activate = FB_ACTIVATE_NOW */
  sys3(54,fbfd,0x4601,(long)var);      /* FBIOPUT_VSCREENINFO */
  /* fix: id16 smem_start16 smem_len20 ... line_length44 = fix[11].
     v2.0 usaba fix[12] (mmio_start) como stride: solo pintaba la
     primera linea. Sanidad: stride entre ancho*bpp y 4x eso. */
  fb_stride=fix[11];
  u32 minstride=var[0]*(var[6]/8);
  if(fb_stride<minstride||fb_stride>minstride*4)fb_stride=minstride;
  long len=fix[5]; /* smem_len */
  if(len<=0)len=(long)fb_stride*var[1]*2;
  fb_len=(u32)len;
  long m=sys6(192,0,len,3,1,fbfd,0);   /* mmap2 RW, MAP_SHARED */
  if(m<0&&m>-4096){ fb_errno=m; return 0; }
  fbmem=(unsigned char*)m;
  return 1;
}
static const char*stage_line="S3 MINI";
/* Texto diagnostico que CABE en el panel (480x800 golden):
   escala auto para que len*6*sc <= ancho-24, centrado.
   v2.1 escala 10 fija: 60px/letra, "CACHE ERROR 20" se cortaba
   por la derecha y el errno no se leia en la foto. */
static void text_fit(int y0,const char*s,u32 c){
  int n=slen(s); if(n<1)n=1;
  int sc=1; while(sc<8&&(n*6*(sc+1))<=(int)var[0]-24)sc++;
  int w=n*6*sc-sc; int x=((int)var[0]-w)>>1; if(x<0)x=0;
  text(x,y0,sc,s,c);
}
static void paint_stage(const char*label,u32 bg){
  if(!fbmem)return;
  fill(bg);
  text_fit((int)var[1]>>3,label,0xFFFFFF);
  text_fit(((int)var[1]>>3)+110,stage_line,0xFFFFFF);
  text_fit((int)var[1]-90,"480X800",0xAAAAAA);
  var[5]=0; sys3(54,fbfd,0x4606,(long)var); /* FBIOPAN_DISPLAY */
}

/* v2.0: PID1 nostdlib supervisor. Rust/musl como PID1 moria en
   golden kernel 3.0; como hijo supervisado es la ruta. Monta
   cache (p23 golden, 826MB), lanza /cache/android2rust/asteroid
   (Asteroid completo armv7), espera, y si muere pinta ERROR con
   el codigo, LED contando, y relanza. Nunca sale: PID1. */
static void slog(const char*s){
  /* v2.0: wr() abria sin O_CREAT/O_APPEND: el log no se creaba.
     Ahora append+create+fsync en cache y SD externa si monta. */
  const char*paths[2]={"/cache/android2rust/supervisor.log",
    "/external_sd/asteroid-supervisor.log"};
  for(int i=0;i<2;i++){
    long fd=sys3(5,(long)paths[i],1|0100|02000,0644);
    if(fd>=0){ sys3(4,fd,(long)s,slen(s)); sys3(118,fd,0,0); sys3(6,fd,0,0); }
  }
  klog(s);
}
static void slog_raw(const char*buf,long n){
  const char*paths[2]={"/cache/android2rust/asteroid-stdout.log",
    "/external_sd/asteroid-stdout.log"};
  for(int i=0;i<2;i++){
    long fd=sys3(5,(long)paths[i],1|0100|02000,0644);
    if(fd>=0){ sys3(4,fd,(long)buf,n); sys3(118,fd,0,0); sys3(6,fd,0,0); }
  }
}
static void slog_num(const char*pre,long n){
  char buf[96]; int i=0;
  while(pre[i]&&i<70){buf[i]=pre[i];i++;}
  if(n<0){buf[i++]='-';n=-n;}
  char tmp[20]; int t=0;
  if(n==0)tmp[t++]='0';
  while(n>0){tmp[t++]='0'+n%10;n/=10;}
  while(t>0)buf[i++]=tmp[--t];
  buf[i++]='\n'; buf[i]=0; slog(buf);
}
static long try_mount(const char*dev,const char*dir,const char*fs){
  long e=sys5(21,(long)dev,(long)dir,(long)fs,0,0);
  slog_num("mount errno=",e<0?-e:0);
  return e;
}
static int exists(const char*path){
  long fd=sys3(5,(long)path,0,0);
  if(fd>=0){ sys3(6,fd,0,0); return 1; }
  return 0;
}
static void fatal_cache(long e){
  char buf[32]={'C','A','C','H','E',' ','E','R','R','O','R',' ',0};
  long n=e<0?-e:e; int i=12;
  if(n>=10)buf[i++]='0'+(n/10)%10;
  buf[i++]='0'+n%10; buf[i]=0;
  stage_line=buf;
  for(;;){ paint_stage("ASTEROID",0x960A0A);
    led(1); msleep(500); led(0); msleep(2500); }
}
static int mount_cache(void){
  sys3(39,(long)"/cache",0755,0);
  sys3(39,(long)"/dev/block",0755,0);
  sys3(39,(long)"/external_sd",0755,0);
  /* SD primero (nodo BLOQUE): log persistente aunque cache falle */
  node_blk("/dev/block/mmcblk1p1",179,65);
  node_blk("/dev/block/mmcblk1",179,64);
  long esd=try_mount("/dev/block/mmcblk1p1","/external_sd","vfat");
  if(esd<0&&esd!=-16)
    try_mount("/dev/block/mmcblk1","/external_sd","vfat");
  slog("<6>asteroid-supervisor v2.3 SD intentada, montando cache p23\n");
  /* Espera acotada a que eMMC enumere p23 en sysfs (5 s) */
  for(int i=0;i<25&&!exists("/sys/class/block/mmcblk0p23");i++)msleep(200);
  node_blk("/dev/block/mmcblk0p23",179,23);
  node_blk("/dev/block/mmcblk0p22",179,22);
  node_blk("/dev/block/mmcblk0p25",179,25);
  /* Cache golden p23 ext4 826MB (confirmado TWRP/XDA). Reintentos
     con espera: eMMC lento al arrancar no debe matar el boot. */
  long e=-19;
  const char*fss[3]={"ext4","ext3","ext2"};
  for(int intento=0;intento<5;intento++){
    for(int f=0;f<3;f++){
      e=try_mount("/dev/block/mmcblk0p23","/cache",fss[f]);
      if(e>=0||e==-16)goto montada; /* -16 EBUSY = ya montada */
    }
    msleep(1000);
  }
  slog_num("cache p23 mount fallo errno=",e<0?-e:e);
  fatal_cache(e);
montada:
  slog("<6>asteroid-supervisor v2.3 cache p23 montada\n");
  if(!exists("/cache/android2rust/asteroid")){
    slog("cache montada pero falta /cache/android2rust/asteroid\n");
    stage_line="SIN SISTEMA";
    for(;;){ paint_stage("ASTEROID",0x960A0A);
      led(1); msleep(500); led(0); msleep(2500); }
  }
  return 1;
}
/* v2.3 ERROR 134 = SIGABRT del hijo Asteroid (musl/Rust) en
   kernel 3.0. Causas medibles en codigo: el supervisor solo
   creaba kmsg/console/null/fb; sin /dev/urandom, musl/Rust
   (canario, HashMap RandomState: getrandom no existe en 3.0,
   cae a /dev/urandom) aborta. Y devtmpfs del hijo puede tapar
   nodos. Ahora el supervisor crea el /dev completo ANTES de
   fork: urandom/random/zero/full/tty/ptmx/input, y captura
   stdout+stderr del hijo por pipe a cache Y SD (panic visible
   aunque un log falle). */
static void dev_nodes(void){
  sys3(39,(long)"/dev/graphics",0755,0);
  sys3(39,(long)"/dev/input",0755,0);
  sys3(39,(long)"/dev/pts",0755,0);
  sys3(39,(long)"/dev/block",0755,0);
  node("/dev/null",1,3); node("/dev/zero",1,5);
  node("/dev/full",1,7); node("/dev/random",1,8);
  node("/dev/urandom",1,9); node("/dev/kmsg",1,11);
  node("/dev/tty",5,0); node("/dev/console",5,1);
  node("/dev/ptmx",5,2);
  node("/dev/graphics/fb0",29,0); node("/dev/fb0",29,0);
  for(int i=0;i<16;i++){
    char path[24]={'/','d','e','v','/','i','n','p','u','t','/','e','v','e','n','t',0};
    int j=16; if(i>=10)path[j++]='0'+i/10; path[j++]='0'+i%10; path[j]=0;
    node(path,13,64+i);
  }
}
void _start(void){
  sys3(39,(long)"/proc",0755,0); sys3(39,(long)"/sys",0755,0);
  sys3(39,(long)"/dev",0755,0);
  dev_nodes();
  sys5(21,(long)"proc",(long)"/proc",(long)"proc",0,0);
  sys5(21,(long)"sysfs",(long)"/sys",(long)"sysfs",0,0);
  sys3(39,(long)"/sys/fs/selinux",0755,0);
  sys5(21,(long)"selinuxfs",(long)"/sys/fs/selinux",(long)"selinuxfs",0,0);
  wr("/sys/fs/selinux/enforce","0");
  int fbok=fb_init();
  if(fbok){ stage_line="S3 MINI"; paint_stage("ASTEROID",0x0A3C7A); }
  mount_cache();
  slog("<6>asteroid-supervisor v2.3 cache montada, sistema presente\n"); slog_num("fb xres=",var[0]); slog_num("fb yres=",var[1]); slog_num("fb bpp=",var[6]); slog_num("fb stride=",fb_stride); slog_num("fb smem=",fb_len);
  int intento=0;
  for(;;){
    intento++;
    if(fbok){ stage_line="CARGANDO"; paint_stage("ASTEROID",0x0A3C7A); }
    dev_nodes(); /* /dev completo otra vez antes de cada intento */
    sys3(39,(long)"/cache/android2rust/data",0755,0);
    sys3(39,(long)"/cache/android2rust/data/tmp",0755,0);
    long pipefd[2]={-1,-1};
    sys3(42,(long)pipefd,0,0); /* pipe: captura panic del hijo */
    long pid=sys3(2,0,0,0); /* fork */
    if(pid==0){
      /* Hijo: Asteroid completo. stdin /dev/null (fd 0 valido:
         std de Rust sanea 0/1/2 y sin /dev/null aborta),
         stdout+stderr al pipe que el supervisor vuelca a
         cache y SD. Stack rlimit 64MB para el hilo Dalvik. */
      long nfd=sys3(5,(long)"/dev/null",0,0);
      if(nfd>=0)sys3(63,nfd,0,0);
      if(pipefd[1]>=0){ sys3(63,pipefd[1],1,0); sys3(63,pipefd[1],2,0); }
      long rl[2]={64L*1024*1024,64L*1024*1024};
      sys3(75,3,(long)rl,0); /* setrlimit RLIMIT_STACK */
      const char*argv[2]={"/cache/android2rust/asteroid",0};
      const char*envp[7]={"PATH=/cache/android2rust:/sbin:/system/bin",
        "HOME=/cache/android2rust/data","TMPDIR=/cache/android2rust/data/tmp",
        "RUST_BACKTRACE=1","RUST_LIB_BACKTRACE=1","TZ=Europe/Madrid",0};
      long e=sys3(11,(long)"/cache/android2rust/asteroid",(long)argv,(long)envp);
      /* exec fallo: salir con errno como codigo */
      sys3(1,(long)(e<0?-e:127),0,0);
      for(;;)msleep(1000);
    }
    if(pid<0){ led_errno(pid); }
    slog_num("asteroid hijo intento=",intento);
    if(pipefd[1]>=0)sys3(6,pipefd[1],0,0);
    if(pipefd[0]>=0)sys3(55,pipefd[0],4,2048); /* fcntl O_NONBLOCK */
    int status=0; long w;
    /* Drenar pipe mientras vive: panic a cache+SD sin bloquear
       al hijo si escribe mucho. wait4 WNOHANG=1. */
    for(;;){
      char buf[1024]; long n;
      if(pipefd[0]>=0)
        while((n=sys3(3,pipefd[0],(long)buf,1024))>0)slog_raw(buf,n);
      w=sys5(114,pid,(long)&status,1,0,0);
      if(w==pid)break;
      if(w<0&&w!=-4)break;
      msleep(100);
    }
    if(pipefd[0]>=0){
      char buf[1024]; long n;
      while((n=sys3(3,pipefd[0],(long)buf,1024))>0)slog_raw(buf,n);
      sys3(6,pipefd[0],0,0);
    }
    long code=(status>>8)&0xff;
    if((status&0x7f)!=0)code=128+(status&0x7f); /* senal */
    slog_num("asteroid salio codigo=",code); slog_num("asteroid status=",status);
    fbok=fb_init(); /* hijo pudo cambiar var/pan: recuperar modo */
    if(fbok){
      char buf[24]={'E','R','R','O','R',' ',0};
      int i=6; long n=code;
      if(n>=100)buf[i++]='0'+(n/100)%10;
      if(n>=10)buf[i++]='0'+(n/10)%10;
      buf[i++]='0'+n%10; buf[i]=0;
      stage_line=buf; paint_stage("ASTEROID",0x960A0A);
    }
    /* v2.2: nada de bucle rapido. LED cuenta el codigo UNA vez
       lento; 2 intentos maximo con 10 s entre ellos; despues
       ERROR legible fijo repintado, latido lento. */
    { long n=code>40?40:code;
      for(long i=0;i<n;i++){ led(1); msleep(300); led(0); msleep(300); } }
    if(intento>=2){
      slog("2 muertes: quedo en ERROR fijo, log en cache/SD\n");
      for(;;){
        fbok=fb_init();
        if(fbok){ char buf[24]={'E','R','R','O','R',' ',0}; int i=6; long n=code;
          if(n>=100)buf[i++]='0'+(n/100)%10;
          if(n>=10)buf[i++]='0'+(n/10)%10;
          buf[i++]='0'+n%10; buf[i]=0;
          stage_line=buf; paint_stage("ASTEROID",0x960A0A); }
        led(1); msleep(500); led(0); msleep(2500);
      }
    }
    msleep(10000);
  }
}
