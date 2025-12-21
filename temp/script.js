// const {exec} = require("child_process");

// exec("../home/executor", (error, stdout, stderr) => {
//     if (error) {
//         console.log("error: ", error);
//     } else if (stdout) {
//         console.log("stdout: ", stdout);
//     } else {
//         console.log("stderr: ", stderr);
//     }
// })
// setTimeout(() => console.log("done"), 5000)

// console.log("hello there")

// for (let i = 1; i <= 10; i++) {
//     setTimeout(() => console.log(i), i * 1000);
// }


let json = `{"Binds":null,"ContainerIDFile":"","LogConfig":{"Type":"json-file","Config":{}},"NetworkMode":"bridge","PortBindings":{"8000/tcp":[{"HostIp":"","HostPort":"8000"}]},"RestartPolicy":{"Name":"no","MaximumRetryCount":0},"AutoRemove":true,"VolumeDriver":"","VolumesFrom":null,"ConsoleSize":[16,177],"CapAdd":null,"CapDrop":["ALL"],"CgroupnsMode":"private","Dns":[],"DnsOptions":[],"DnsSearch":[],"ExtraHosts":null,"GroupAdd":null,"IpcMode":"private","Cgroup":"","Links":null,"OomScoreAdj":0,"PidMode":"","Privileged":false,"PublishAllPorts":false,"ReadonlyRootfs":true,"SecurityOpt":["no-new-privileges"],"Tmpfs":{"/tmp":"rw,nosuid,nodev,noexec,size=128m","/work":"rw,nosuid,nodev,exec,size=128m"},"UTSMode":"","UsernsMode":"","ShmSize":67108864,"Runtime":"runc","Isolation":"","CpuShares":0,"Memory":268435456,"NanoCpus":500000000,"CgroupParent":"","BlkioWeight":0,"BlkioWeightDevice":[],"BlkioDeviceReadBps":[],"BlkioDeviceWriteBps":[],"BlkioDeviceReadIOps":[],"BlkioDeviceWriteIOps":[],"CpuPeriod":0,"CpuQuota":0,"CpuRealtimePeriod":0,"CpuRealtimeRuntime":0,"CpusetCpus":"","CpusetMems":"","Devices":[],"DeviceCgroupRules":null,"DeviceRequests":null,"MemoryReservation":0,"MemorySwap":536870912,"MemorySwappiness":null,"OomKillDisable":null,"PidsLimit":64,"Ulimits":[],"CpuCount":0,"CpuPercent":0,"IOMaximumIOps":0,"IOMaximumBandwidth":0,"MaskedPaths":["/proc/asound","/proc/acpi","/proc/interrupts","/proc/kcore","/proc/keys","/proc/latency_stats","/proc/timer_list","/proc/timer_stats","/proc/sched_debug","/proc/scsi","/sys/firmware","/sys/devices/virtual/powercap","/sys/devices/system/cpu/cpu0/thermal_throttle","/sys/devices/system/cpu/cpu1/thermal_throttle","/sys/devices/system/cpu/cpu2/thermal_throttle","/sys/devices/system/cpu/cpu3/thermal_throttle","/sys/devices/system/cpu/cpu4/thermal_throttle","/sys/devices/system/cpu/cpu5/thermal_throttle","/sys/devices/system/cpu/cpu6/thermal_throttle","/sys/devices/system/cpu/cpu7/thermal_throttle","/sys/devices/system/cpu/cpu8/thermal_throttle","/sys/devices/system/cpu/cpu9/thermal_throttle","/sys/devices/system/cpu/cpu10/thermal_throttle","/sys/devices/system/cpu/cpu11/thermal_throttle","/sys/devices/system/cpu/cpu12/thermal_throttle","/sys/devices/system/cpu/cpu13/thermal_throttle","/sys/devices/system/cpu/cpu14/thermal_throttle","/sys/devices/system/cpu/cpu15/thermal_throttle"],"ReadonlyPaths":["/proc/bus","/proc/fs","/proc/irq","/proc/sys","/proc/sysrq-trigger"]}`
let object = JSON.parse(json)

console.log(object)