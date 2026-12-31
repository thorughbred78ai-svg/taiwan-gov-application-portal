# 政府申請整合平台

參考國內外 MIT 概念（SaralSeva 申請/進度追蹤、動態表單入口、台灣 MyData/我的E政府入口模式），原創實作，未複製程式。

## 資安第一
- 不蒐集個資、不存憑證、不代送、不上傳證件；無 POST 申請端點。
- 官方連結僅 https .gov.tw；資格/書表/費用/進度以官方為準。
- 進度只存瀏覽器 localStorage；搜尋輸入上限 100 字元。
- CSP/nosniff/frame DENY/no-referrer/permissions-policy/no-store；預設 127.0.0.1。
- 對外部署須另加認證、TLS、機關授權與個資法評估，未授權不得冒充官方。
