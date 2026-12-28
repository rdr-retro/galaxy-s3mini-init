/* Asteroid supervisor v2.1 nostdlib — Galaxy S3 mini GT-I8190.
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
  sys3(14,(long)p,020666,dev);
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
  const char*abc="ACDEIMOPRST";
  for(int i=0;abc[i];i++)if(ch==abc[i])return i;
  if(ch>='0'&&ch<='9')return 11+ch-'0'; return 21;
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
static void paint_stage(const char*label,u32 bg){
  if(!fbmem)return;
  fill(bg);
  text(30,60,10,label,0xFFFFFF);
  text(30,160,10,stage_line,0xFFFFFF);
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
static int mount_cache(void){
  sys3(39,(long)"/cache",0755,0);
  sys3(39,(long)"/dev/block",0755,0);
  node("/dev/block/mmcblk0p23",179,23);
  node("/dev/block/mmcblk0p22",179,22);
  node("/dev/block/mmcblk0p25",179,25);
  long e=sys5(21,(long)"/dev/block/mmcblk0p23",(long)"/cache",(long)"ext4",0,0);
  if(e<0&&e!=-16){ /* -16 EBUSY = ya montada */
    char buf[32]={'C','A','C','H','E',' ','E','R','R','O','R',' ',0};
    long n=-e; int i=12;
    if(n>=10)buf[i++]='0'+(n/10)%10;
    buf[i++]='0'+n%10; buf[i]=0;
    stage_line=buf; paint_stage("ASTEROID",0x960A0A);
    led_errno(e);
  }
  sys3(39,(long)"/external_sd",0755,0);
  node("/dev/block/mmcblk1p1",179,65); node("/dev/block/mmcblk1",179,64);
  sys5(21,(long)"/dev/block/mmcblk1p1",(long)"/external_sd",(long)"vfat",0,0);
  return 1;
}
void _start(void){
  sys3(39,(long)"/proc",0755,0); sys3(39,(long)"/sys",0755,0);
  sys3(39,(long)"/dev",0755,0);
  node("/dev/kmsg",1,11); node("/dev/console",5,1); node("/dev/null",1,3);
  sys5(21,(long)"proc",(long)"/proc",(long)"proc",0,0);
  sys5(21,(long)"sysfs",(long)"/sys",(long)"sysfs",0,0);
  sys3(39,(long)"/sys/fs/selinux",0755,0);
  sys5(21,(long)"selinuxfs",(long)"/sys/fs/selinux",(long)"selinuxfs",0,0);
  wr("/sys/fs/selinux/enforce","0");
  int fbok=fb_init();
  if(fbok){ stage_line="S3 MINI"; paint_stage("ASTEROID",0x0A3C7A); }
  mount_cache();
  slog("<6>asteroid-supervisor v2.1 cache montada\n"); slog_num("fb xres=",var[0]); slog_num("fb yres=",var[1]); slog_num("fb bpp=",var[6]); slog_num("fb stride=",fb_stride); slog_num("fb smem=",fb_len);
  int intento=0;
  for(;;){
    intento++;
    if(fbok){ stage_line="CARGANDO"; paint_stage("ASTEROID",0x0A3C7A); }
    long pid=sys3(2,0,0,0); /* fork */
    if(pid==0){
      /* Hijo: Asteroid completo. Consola y entorno minimos. */
      long cfd=sys3(5,(long)"/cache/android2rust/asteroid-stdout.log",1|0100|02000,0644);
      if(cfd<0)cfd=sys3(5,(long)"/dev/console",2,0);
      if(cfd>=0){ sys3(63,cfd,1,0); sys3(63,cfd,2,0); }
      const char*argv[2]={"/cache/android2rust/asteroid",0};
      const char*envp[4]={"PATH=/cache/android2rust:/sbin:/system/bin",
        "HOME=/cache/android2rust/data","TMPDIR=/cache/android2rust/data/tmp",0};
      long e=sys3(11,(long)"/cache/android2rust/asteroid",(long)argv,(long)envp);
      /* exec fallo: salir con errno como codigo */
      sys3(1,(long)(e<0?-e:127),0,0);
      for(;;)msleep(1000);
    }
    if(pid<0){ led_errno(pid); }
    slog_num("asteroid hijo intento=",intento);
    int status=0; long w;
    /* wait4(pid,&status,0,0) = 114; recoger tambien zombies */
    while((w=sys5(114,pid,(long)&status,0,0,0))<0 && w==-4){}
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
    /* v2.1: nada de bucle rapido. LED cuenta el codigo UNA vez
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
