#!/usr/bin/env bash
set -euo pipefail
IFS=$'\n\t'

# Reads live CPU load, Memory, Swap, Temperature, and Fan Speed stats for Omarchy Shell

emit_cpu_percent() {
  local user nice system idle iowait irq softirq steal _
  IFS=' ' read -r _ user nice system idle iowait irq softirq steal _ < /proc/stat

  local total=$((user + nice + system + idle + iowait + irq + softirq + steal))
  local idle_sum=$((idle + iowait))
  local state_dir="${XDG_RUNTIME_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}}"
  local prev_file="${state_dir}/omarchy_sys_stat.prev"
  local cpu_percent=0

  if [[ -r "$prev_file" ]]; then
    local prev_total=0 prev_idle=0
    if IFS=' ' read -r prev_total prev_idle < "$prev_file" 2>/dev/null; then
      if [[ "$prev_total" =~ ^[0-9]+$ && "$prev_idle" =~ ^[0-9]+$ ]]; then
        local diff_total=$((total - prev_total))
        local diff_idle=$((idle_sum - prev_idle))
        if (( diff_total > 0 )); then
          cpu_percent=$((100 * (diff_total - diff_idle) / diff_total))
        fi
      fi
    fi
  fi

  mkdir -p "$state_dir"
  printf "%d %d\n" "$total" "$idle_sum" > "$prev_file"
  printf "cpu_percent\t%d\n" "$cpu_percent"
}

emit_memory_and_load() {
  awk '
    /^MemTotal:/ { total = $2 }
    /^MemAvailable:/ { avail = $2 }
    /^SwapTotal:/ { stotal = $2 }
    /^SwapFree:/ { sfree = $2 }
    END {
      used = total - avail
      sused = stotal - sfree
      printf "mem_used\t%.1f\nmem_total\t%.1f\nmem_percent\t%.0f\nswap_used\t%.1f\nswap_total\t%.1f\n",
        used/1024/1024, total/1024/1024, (used > 0 && total > 0 ? (used/total)*100 : 0), sused/1024/1024, stotal/1024/1024
    }
  ' /proc/meminfo

  awk '{ printf "load_1\t%s\nload_5\t%s\nload_15\t%s\n", $1, $2, $3 }' /proc/loadavg
  nproc | awk '{ printf "cpu_cores\t%s\n", $1 }'
}

emit_cpu_temp() {
  local temp=""
  if [[ -r /sys/class/thermal/thermal_zone0/temp ]]; then
    if read -r temp < /sys/class/thermal/thermal_zone0/temp 2>/dev/null; then
      if [[ "$temp" =~ ^[0-9]+$ ]]; then
        printf "cpu_temp\t%d\n" "$((temp / 1000))"
        return
      fi
    fi
  fi
}

format_fan_label() {
  local raw="$1"
  case "$raw" in
    cpu_fan|CPU*) printf "CPU Fan" ;;
    gpu_fan|GPU*) printf "GPU Fan" ;;
    sys_fan*|chassis*) printf "Chassis Fan" ;;
    "") printf "System Fan" ;;
    *)
      local cleaned="${raw//_/ }"
      printf "%s" "$cleaned"
      ;;
  esac
}

emit_fan_stats() {
  local fan_available=0
  local best_rpm=0
  local best_max=0
  local best_label=""
  local best_is_cpu=0
  local fan_count=0
  local summary=""

  local prev_nullglob
  prev_nullglob="$(shopt -p nullglob || true)"
  shopt -s nullglob

  local input_path
  for input_path in /sys/class/hwmon/hwmon*/fan*_input; do
    local rpm=""
    if ! read -r rpm < "$input_path" 2>/dev/null; then
      continue
    fi
    [[ "$rpm" =~ ^[0-9]+$ ]] || continue

    local dir="${input_path%/*}"
    local base="${input_path##*/}"
    local prefix="${base%_input}"
    local label_path="${dir}/${prefix}_label"
    local max_path="${dir}/${prefix}_max"

    local raw_label=""
    if [[ -r "$label_path" ]]; then
      read -r raw_label < "$label_path" 2>/dev/null || raw_label=""
    fi

    local max_rpm=0
    if [[ -r "$max_path" ]]; then
      local raw_max=""
      if read -r raw_max < "$max_path" 2>/dev/null && [[ "$raw_max" =~ ^[0-9]+$ ]]; then
        max_rpm="$raw_max"
      fi
    fi

    local display_label
    display_label="$(format_fan_label "$raw_label")"
    local is_cpu=0
    if [[ "${raw_label,,}" == *cpu* ]]; then
      is_cpu=1
    fi

    fan_available=1
    fan_count=$((fan_count + 1))

    if [[ -n "$summary" ]]; then
      summary="${summary}  ·  ${display_label}: ${rpm} RPM"
    else
      summary="${display_label}: ${rpm} RPM"
    fi

    if (( fan_count == 1 )) || (( is_cpu == 1 && best_is_cpu == 0 )) || (( is_cpu == best_is_cpu && rpm > best_rpm )); then
      best_rpm="$rpm"
      best_max="$max_rpm"
      best_label="$display_label"
      best_is_cpu="$is_cpu"
    fi
  done

  eval "$prev_nullglob"

  local power_profile=""
  if [[ -r /sys/firmware/acpi/platform_profile ]]; then
    read -r power_profile < /sys/firmware/acpi/platform_profile 2>/dev/null || power_profile=""
  fi

  printf "fan_available\t%d\n" "$fan_available"
  printf "fan_rpm\t%d\n" "$best_rpm"
  printf "fan_max\t%d\n" "$best_max"
  printf "fan_label\t%s\n" "$best_label"
  printf "fan_count\t%d\n" "$fan_count"
  printf "fan_summary\t%s\n" "$summary"
  printf "power_profile\t%s\n" "$power_profile"
}

main() {
  emit_cpu_percent
  emit_memory_and_load
  emit_cpu_temp
  emit_fan_stats
}

main "$@"
