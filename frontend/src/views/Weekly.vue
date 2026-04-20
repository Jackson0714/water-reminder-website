<template>
  <div class="dashboard">
    <!-- 顶部导航 -->
    <div class="nav-bar">
      <div class="nav-left">
        <el-button text @click="$router.push('/')">
          <el-icon><Back /></el-icon>
          返回
        </el-button>
        <span class="logo">📊 周报</span>
      </div>
      <div class="nav-right">
        <el-button text @click="loadData">
          <el-icon><Refresh /></el-icon>
        </el-button>
      </div>
    </div>

    <div class="content">
      <el-card v-if="weeklyReport">
        <template #header>
          <span>{{ weeklyReport.start_date }} ~ {{ weeklyReport.end_date }}</span>
        </template>

        <!-- 统计概览 -->
        <el-row :gutter="16" class="stats">
          <el-col :span="6">
            <div class="stat-item">
              <div class="stat-value">{{ weeklyReport.total_ml }}</div>
              <div class="stat-label">周累计(ml)</div>
            </div>
          </el-col>
          <el-col :span="6">
            <div class="stat-item">
              <div class="stat-value">{{ weeklyReport.daily_avg }}</div>
              <div class="stat-label">日均(ml)</div>
            </div>
          </el-col>
          <el-col :span="6">
            <div class="stat-item">
              <div class="stat-value">{{ weeklyReport.days_met }}/7</div>
              <div class="stat-label">达标天数</div>
            </div>
          </el-col>
          <el-col :span="6">
            <div class="stat-item">
              <div class="stat-value">{{ weeklyReport.overall_pct }}%</div>
              <div class="stat-label">整体完成</div>
            </div>
          </el-col>
        </el-row>

        <!-- 每日明细 -->
        <div class="days-list">
          <div 
            v-for="day in weeklyReport.days" 
            :key="day.date"
            class="day-item"
          >
            <span class="day-date">{{ day.date }}</span>
            <div class="day-progress">
              <el-progress 
                :percentage="day.pct" 
                :stroke-width="8"
                :color="day.met ? '#67c23a' : '#409eff'"
                :show-text="false"
              />
            </div>
            <span class="day-amount">
              {{ day.total_ml }}/{{ day.goal_ml }}ml
              <span v-if="day.met" class="met-badge">✅</span>
            </span>
          </div>
        </div>
      </el-card>

      <el-skeleton v-else :rows="10" animated />
    </div>
  </div>
</template>

<script setup>
import { computed, onMounted } from 'vue'
import { Back, Refresh } from '@element-plus/icons-vue'
import { useWaterStore } from '@/stores/water'

const waterStore = useWaterStore()

const weeklyReport = computed(() => waterStore.weeklyReport)

const loadData = async () => {
  try {
    await waterStore.getWeeklyReport()
  } catch (err) {
    console.error(err)
  }
}

onMounted(() => {
  loadData()
})
</script>

<style scoped>
.nav-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  background: rgba(255, 255, 255, 0.95);
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.1);
}

.nav-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo {
  font-size: 20px;
  font-weight: bold;
}

.content {
  max-width: 600px;
  margin: 24px auto;
  padding: 0 16px;
}

.stats {
  margin-bottom: 24px;
}

.stat-item {
  text-align: center;
}

.stat-value {
  font-size: 24px;
  font-weight: bold;
  color: #409eff;
}

.stat-label {
  font-size: 12px;
  color: #999;
  margin-top: 4px;
}

.days-list {
  margin-top: 16px;
}

.day-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 0;
  border-bottom: 1px solid #eee;
}

.day-item:last-child {
  border-bottom: none;
}

.day-date {
  width: 80px;
  font-size: 14px;
  color: #666;
}

.day-progress {
  flex: 1;
}

.day-amount {
  width: 120px;
  text-align: right;
  font-size: 14px;
}

.met-badge {
  margin-left: 4px;
}
</style>
