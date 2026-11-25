  use chrono::{Weekday,NaiveDate,Datelike};
pub fn middle_day(year: u32) -> Option<chrono::Weekday> {
    if NaiveDate::from_ymd_opt(year as i32 ,2,29).is_some(){
        return None;
    }    
    NaiveDate::from_yo_opt(year as i32, 183).map(|d| d.weekday())

}