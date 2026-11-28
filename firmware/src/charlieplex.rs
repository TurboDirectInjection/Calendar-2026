// Wait for LPTIM update interval (1 s if clock enabled)
// 

// includes function that maps time/date from RTC to lit LEDs, 
// second function that maps lit LED to pin +/- activation,
// third that bilds time-division multiplexing table 
//  (sequence of pins to activate/deactivate, for DMA to cycle through)

use embassy_stm32::rtc;
// use jiff::Unit::{Year, Week, Day, Hour, Minute, Second};
use chrono::{Datelike, Timelike};

fn datetime_naive_to_rtc(date_from: &chrono::NaiveDateTime) -> rtc::DateTime {
    // Grab time & date directly
    let year    = date_from.year() as u16;
    let month    = date_from.month() as u8;
    let day     = date_from.day() as u8;
    let hour    = date_from.hour() as u8;
    let minute      = date_from.minute() as u8;
    let second      = date_from.second() as u8;

    let usecond: u32 = 0; // We don't need that precision here

    // This technically works but 
    // let day_of_week = (date_from.weekday().num_days_from_monday() + 1) as u8;

    let date_to = rtc::DateTime::from(
        year, month, day, day_of_week, hour, minute, second, usecond
    );
}

fn year_to_led (year: u8) -> u32 {

}

enum Weekday {
    Monday,
    Tuesday
}

fn rtc_to_leds() {
    
}