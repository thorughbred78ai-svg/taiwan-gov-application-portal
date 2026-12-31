
// Government application catalogue. Creator: HHHuang. License: MIT.
// SECURITY-FIRST DESIGN: this service never collects personal data,
// credentials, certificates or application contents, and never submits
// anything to an agency. It only helps find the official channel,
// prepare a checklist, and (client-side only) track progress locally.
use serde::Serialize;
#[derive(Clone,Serialize)]
pub struct Entry{pub id:&'static str,pub category:&'static str,pub title_zh:&'static str,pub title_en:&'static str,pub agency_zh:&'static str,pub keywords:&'static str,pub official_url:&'static str,pub auth_zh:&'static str,pub documents_zh:&'static[&'static str],pub steps_zh:&'static[&'static str],pub progress_zh:&'static str}
pub const ENTRIES:&[Entry]=&[
Entry{id:"gov-tw",category:"綜合入口",title_zh:"我的E政府線上申辦總入口",title_en:"Gov.tw online services portal",agency_zh:"數位發展部",keywords:"政府 申辦 線上申請 服務 入口 查詢 進度 補助 證明",official_url:"https://www.gov.tw",auth_zh:"依各服務：自然人憑證／行動自然人憑證／健保卡／帳號",documents_zh:&["身分證明文件","各申請項目規定附件"],steps_zh:&["關鍵字搜尋服務","確認承辦機關與資格","至官方網站申辦","保存官方受理編號於本機追蹤"],progress_zh:"以官方受理編號在承辦機關網站查詢"},
Entry{id:"mydata",category:"個人資料下載",title_zh:"MyData 個人化資料下載",title_en:"MyData personal data download",agency_zh:"數位發展部",keywords:"下載 資料 戶籍 地籍 勞保 稅務 個人資料 mydata",official_url:"https://mydata.nat.gov.tw",auth_zh:"自然人憑證／行動自然人憑證等官方驗證",documents_zh:&["官方身分驗證工具"],steps_zh:&["官方網站登入","選擇資料項目","下載後妥善保管，勿上傳不明網站"],progress_zh:"下載結果以官方平台顯示為準"},
Entry{id:"household",category:"戶政",title_zh:"戶籍謄本與戶政申辦",title_en:"Household registration services",agency_zh:"內政部戶政司",keywords:"戶籍謄本 戶口名簿 身分證 遷徙 出生 結婚 戶政",official_url:"https://www.ris.gov.tw",auth_zh:"自然人憑證／行動自然人憑證（依項目）",documents_zh:&["身分證明文件","申請項目規定證明"],steps_zh:&["確認申請種類與份數","官方網站申辦或臨櫃","下載電子謄本或領件"],progress_zh:"於戶政官方申辦頁查詢"},
Entry{id:"tax",category:"稅務",title_zh:"稅務證明與申報",title_en:"Tax certificates and filing",agency_zh:"財政部",keywords:"稅務 財產所得 納稅證明 無欠稅 報稅 房屋稅 地價稅",official_url:"https://etax.nat.gov.tw",auth_zh:"自然人憑證／健保卡／行動憑證（依項目）",documents_zh:&["身分證明文件","稅務申請附件"],steps_zh:&["選擇證明或申報項目","官方網站驗證申辦","下載證明並核對年度"],progress_zh:"於稅務入口網查詢辦理狀態"},
Entry{id:"land",category:"地政",title_zh:"地政謄本與登記申辦",title_en:"Land registration services",agency_zh:"內政部地政司／各地政事務所",keywords:"地籍謄本 土地 建物 登記 實價 產權 地政",official_url:"https://www.gov.tw",auth_zh:"自然人憑證／行動自然人憑證（依項目）",documents_zh:&["身分證明文件","地號／建號","登記原因證明文件"],steps_zh:&["由總入口搜尋地政服務","確認轄區地政事務所","官方網站申辦繳費","下載謄本或查詢案件"],progress_zh:"以收件字號於地政官方系統查詢"},
Entry{id:"labor",category:"勞保勞退",title_zh:"勞保與勞退查詢申請",title_en:"Labor insurance and pension",agency_zh:"勞動部勞工保險局",keywords:"勞保 年資 給付 勞退 專戶 投保 退休",official_url:"https://www.gov.tw",auth_zh:"自然人憑證／行動自然人憑證（依項目）",documents_zh:&["身分證明文件","給付申請附件"],steps_zh:&["由總入口搜尋勞保局e化服務","官方網站驗證","查詢或申請給付"],progress_zh:"於勞保局官方系統查詢"},
Entry{id:"health",category:"健保",title_zh:"健保卡與健保資料服務",title_en:"National health insurance services",agency_zh:"衛生福利部中央健康保險署",keywords:"健保卡 換發 投保 健康存摺 繳費證明 健保",official_url:"https://www.gov.tw",auth_zh:"健保快易通／自然人憑證（依項目）",documents_zh:&["身分證明文件","照片（換卡依規定）"],steps_zh:&["由總入口搜尋健保服務","官方網站或官方App申辦","確認寄送與繳費方式"],progress_zh:"於健保署官方系統查詢"},
Entry{id:"vehicle",category:"監理交通",title_zh:"監理與車輛申辦",title_en:"Motor vehicle services",agency_zh:"交通部公路局",keywords:"駕照 行照 牌照 違規 車輛 監理 汽燃費",official_url:"https://www.gov.tw",auth_zh:"自然人憑證／監理服務網驗證（依項目）",documents_zh:&["身分證明文件","駕照／行照"],steps_zh:&["由總入口搜尋監理服務","官方網站申辦繳費","保存收據與受理編號"],progress_zh:"於監理官方系統查詢"},
Entry{id:"police-record",category:"警政",title_zh:"警察刑事紀錄證明",title_en:"Police criminal record certificate",agency_zh:"內政部警政署",keywords:"良民證 警察刑事紀錄證明 無犯罪紀錄",official_url:"https://www.gov.tw",auth_zh:"依官方公告",documents_zh:&["身分證明文件","申請表"],steps_zh:&["由總入口搜尋警察刑事紀錄證明","官方網站申請","依通知領件"],progress_zh:"於警政官方申請頁查詢"},
Entry{id:"immigration",category:"移民入出國",title_zh:"入出國與移民申辦",title_en:"Immigration services",agency_zh:"內政部移民署",keywords:"入出國日期證明 居留證 移民 護照相關",official_url:"https://www.gov.tw",auth_zh:"依官方公告",documents_zh:&["身分／居留證明文件","申請附件"],steps_zh:&["由總入口搜尋移民署服務","官方網站申辦","下載或領件"],progress_zh:"於移民署官方系統查詢"},
Entry{id:"subsidy",category:"補助獎勵",title_zh:"政府補助與獎勵申請",title_en:"Government grants and subsidies",agency_zh:"各主管機關",keywords:"補助 獎勵 計畫申請 sbir 文化補助 企業補助",official_url:"https://www.gov.tw",auth_zh:"依計畫公告",documents_zh:&["計畫書","資格證明","預算表"],steps_zh:&["確認公告期限與資格","下載官方申請資料","官方系統送件","保存送件證明"],progress_zh:"於該計畫官方系統查詢審查進度"},
Entry{id:"procurement",category:"採購標案",title_zh:"政府採購與標案查詢",title_en:"Government procurement",agency_zh:"行政院公共工程委員會",keywords:"標案 採購 投標 決標 政府電子採購",official_url:"https://www.gov.tw",auth_zh:"廠商憑證（投標依規定）",documents_zh:&["投標文件","廠商資格證明"],steps_zh:&["由總入口搜尋政府電子採購","下載招標文件","官方系統投標"],progress_zh:"於採購官方系統查詢"},
Entry{id:"business",category:"工商登記",title_zh:"公司與商業登記申辦",title_en:"Business registration",agency_zh:"經濟部／地方政府",keywords:"公司登記 商業登記 營業登記 工商 設立 變更",official_url:"https://www.gov.tw",auth_zh:"工商憑證／自然人憑證（依項目）",documents_zh:&["申請書","章程","負責人身分證明","資本額證明"],steps_zh:&["由總入口搜尋工商登記","官方網站預查名稱","線上送件繳費"],progress_zh:"以申請案號於官方系統查詢"},
Entry{id:"construction",category:"建管工務",title_zh:"建築與公共工程申辦",title_en:"Construction permits",agency_zh:"內政部國土管理署／地方政府",keywords:"建築執照 使用執照 建管 施工 道路挖掘 公共工程",official_url:"https://www.gov.tw",auth_zh:"依地方政府公告",documents_zh:&["申請書","設計圖說","土地權利證明","專業技師簽證"],steps_zh:&["確認轄區與申請種類","下載官方書表","官方系統或臨櫃送件","補正與審查追蹤"],progress_zh:"以收件號於轄區官方系統查詢"},
Entry{id:"water",category:"水利水務",title_zh:"水利與水務申辦",title_en:"Water resources applications",agency_zh:"經濟部水利署／地方政府",keywords:"水權 河川 使用許可 排水 污水 水利 水務",official_url:"https://www.gov.tw",auth_zh:"依主管機關公告",documents_zh:&["申請書","位置圖","權利證明","計畫書"],steps_zh:&["確認中央或地方主管機關","下載官方書表","官方管道送件","會勘補正追蹤"],progress_zh:"以收件文號向主管機關查詢"},
Entry{id:"social",category:"社福長照",title_zh:"社會福利與長照申請",title_en:"Social welfare and long-term care",agency_zh:"衛生福利部／地方政府",keywords:"長照 社會福利 補助 身心障礙 老人 兒少",official_url:"https://www.gov.tw",auth_zh:"依項目公告",documents_zh:&["身分證明文件","戶籍資料","評估或診斷證明"],steps_zh:&["確認資格與轄區","官方網站或1966等官方管道申請","接受評估","核定後追蹤服務"],progress_zh:"於地方政府或主管機關官方管道查詢"},
];
pub fn score(e:&Entry,q:&str)->i32{
 let q=q.trim().to_lowercase(); if q.is_empty(){return 1}
 let hay=format!("{} {} {} {} {}",e.category,e.title_zh,e.title_en.to_lowercase(),e.agency_zh,e.keywords);
 let mut s=0;
 for tok in q.split_whitespace(){ if hay.contains(tok){s+=10} }
 if hay.contains(&q){s+=20}
 // similar-service help: shared bigrams for Chinese queries without spaces
 let chars:Vec<char>=q.chars().collect();
 for w in chars.windows(2){let b:String=w.iter().collect(); if hay.contains(&b){s+=2}}
 s
}
pub fn search(q:&str,cat:&str)->Vec<&'static Entry>{
 let mut v:Vec<_>=ENTRIES.iter().filter(|e|cat.is_empty()||e.category==cat).map(|e|(score(e,q),e)).filter(|(s,_)|q.trim().is_empty()||*s>0).collect();
 v.sort_by(|a,b|b.0.cmp(&a.0)); v.into_iter().map(|(_,e)|e).collect()
}
pub fn similar(id:&str)->Vec<&'static Entry>{
 let Some(base)=ENTRIES.iter().find(|e|e.id==id)else{return vec![]};
 let mut v:Vec<_>=ENTRIES.iter().filter(|e|e.id!=id).map(|e|{
   let mut s=if e.category==base.category{20}else{0};
   let bc:Vec<char>=base.keywords.chars().collect(); for w in bc.windows(2){let b:String=w.iter().collect(); if e.keywords.contains(&b){s+=1}}
   (s,e)}).filter(|(s,_)|*s>0).collect();
 v.sort_by(|a,b|b.0.cmp(&a.0)); v.truncate(5); v.into_iter().map(|(_,e)|e).collect()
}
#[cfg(test)]mod tests{use super::*;
#[test]fn keyword_and_similar(){assert_eq!(search("戶籍謄本","")[0].id,"household");assert!(!similar("household").is_empty())}
#[test]fn official_https_only(){assert!(ENTRIES.iter().all(|e|e.official_url.starts_with("https://")&&(e.official_url.contains(".gov.tw"))))}
}
