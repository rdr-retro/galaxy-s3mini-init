/* Asteroid wrapper v1.1 nostdlib — Galaxy S3 mini GT-I8190.
   v1.0 (Rust/musl) siguio en bootloop sin LED lento ni color.
   Este init no usa libc ni std: solo syscalls crudas ARM EABI,
   sin TLS ni runtime. Si vive: el problema era Rust/musl como
   PID 1 en kernel 3.0. Si tampoco: no se ejecuta PID 1 (reempaque).
   LED lento + color 12 s, luego exec /init.orig; si exec falla,
   se queda vivo parpadeando lento. */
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
/* ARM EABI: exit1 write4 open5 close6 execve11 mknod14 mount21
   umount2 52 mkdir39 nanosleep162 */
static int slen(const char*s){int i=0;while(s[i])i++;return i;}
static void wr(const char*p,const char*s){
  long fd=sys3(5,(long)p,1,0); if(fd<0)return;
  sys3(4,fd,(long)s,slen(s)); sys3(6,fd,0,0);
}
static void klog(const char*s){wr("/dev/kmsg",s);}
static void sleep1(void){ long ts[2]={1,0}; sys3(162,(long)ts,0,0); }
static void led(int on){
  const char*v=on?"255":"0";
  wr("/sys/class/leds/button-backlight/brightness",v);
  wr("/sys/class/leds/touchkey/brightness",v);
  wr("/sys/class/sec/sec_touchkey/brightness",v);
}
static unsigned char fb[480*800*4];
static void paint(int on){
  unsigned char r=on?0:60,g=on?180:30,b=on?60:160;
  for(int i=0;i<480*800;i++){fb[i*4]=b;fb[i*4+1]=g;fb[i*4+2]=r;fb[i*4+3]=255;}
  const char*paths[2]={"/dev/graphics/fb0","/dev/fb0"};
  for(int k=0;k<2;k++){
    long fd=sys3(5,(long)paths[k],1,0); if(fd<0)continue;
    long off=0,total=480*800*4;
    while(off<total){ long w=sys3(4,fd,(long)(fb+off),total-off); if(w<=0)break; off+=w; }
    sys3(6,fd,0,0); break;
  }
}
static void node(const char*p,long major,long minor){
  long dev=(minor&0xff)|(major<<8)|((minor&~0xffL)<<12);
  sys3(14,(long)p,020666,dev);
}
void _start(void){
  node("/dev/kmsg",1,11); node("/dev/console",5,1);
  node("/dev/null",1,3); node("/dev/graphics/fb0",29,0); node("/dev/fb0",29,0);
  klog("<6>asteroid-wrapper v1.1 nostdlib PID1\n");
  sys5(21,(long)"proc",(long)"/proc",(long)"proc",0,0);
  sys5(21,(long)"sysfs",(long)"/sys",(long)"sysfs",0,0);
  wr("/sys/class/graphics/fb0/blank","0");
  for(int i=0;i<12;i++){ led(i%2==0); paint(i%2==0); sleep1(); }
  led(0);
  klog("<6>asteroid-wrapper v1.1 exec /init.orig\n");
  sys3(52,(long)"/sys",0,0); sys3(52,(long)"/proc",0,0);
  const char*argv[2]={"/init",0}; const char*envp[1]={0};
  sys3(11,(long)"/init.orig",(long)argv,(long)envp);
  klog("<6>asteroid-wrapper v1.1 exec fallo, vivo\n");
  /* Remontar para seguir con LED/color si exec fallo. */
  sys5(21,(long)"proc",(long)"/proc",(long)"proc",0,0);
  sys5(21,(long)"sysfs",(long)"/sys",(long)"sysfs",0,0);
  int on=0;
  for(;;){ on=!on; led(on); paint(on); sleep1(); }
}
