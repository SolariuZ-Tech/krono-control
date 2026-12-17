# Krono Control — User guide

[Back to README](../../README.md) · [Español](../es/GUIA_USUARIO.md) · [Català](../ca/GUIA_USUARI.md)

## 1. What does Krono Control do?

Krono Control is a desktop application for students. It brings together attendance tracking, a daily and weekly timetable, assignments and exams, and sticky-note style notes. It works offline and stores information on your own computer.

![Krono Control main window](../assets/screenshots/en/overview.png)

## 2. First launch and initial setup

1. Open Krono Control. The initial configuration contains three sample subjects; replace them with your own.
2. Open **Settings**.
3. Choose the interface language: Spanish, English or Catalan.
4. Choose the label used for subjects (for example, Subjects, Modules or Courses).
5. Optionally enter your institution, course/group and name.
6. Set the number of course weeks, the absence limit percentage and the duration of a class.
7. Add your subjects: code, name, classes per week, optional total hours and colour.
8. Build the Monday-to-Friday timetable by adding time slots and assigning a subject to each slot.

![Initial settings](../assets/screenshots/en/settings.png)

If a subject's total hours are left empty (Auto), the app calculates them using classes per week × course weeks × class duration. The weekly class count is updated according to the timetable you create.

## 3. Attendance

The **Absences** section shows missed hours, the percentage used, a progress bar and the remaining allowance for each subject. A GLOBAL row shows the combined total.

![Attendance overview](../assets/screenshots/en/attendance.png)

The colour indicators communicate the amount of the allowance already used:
- Green/blue: less than half of the allowance used.
- Yellow/orange: at least half used.
- Red: 95% or more used, or less than 0.9 percentage points remain before the limit.

Use the filters to show all absences, unjustified absences only or justified absences only.

To add an absence:
1. Select the subject.
2. Choose the date.
3. Enter the amount in classes or hours.
4. Mark it as justified if appropriate.
5. Optionally add a note and select **Add**.

Below the form, the **absence calendar** shows each month that has absences, grouped by year. Hover over a marked day for a summary, or click it to edit or delete. Blue means excused, green means unexcused, and a split day has both. You can also filter it by subject.

## 4. Schedule

### Today

The Today view shows the day's classes and their current status, such as when a class starts, whether it is in progress and when it has finished.

![Today's timetable](../assets/screenshots/en/timetable-today.png)

Next to a class:
- **Absence** records an unjustified absence for that class.
- **Excused** records a justified absence.
- If an absence already exists, its label and a delete control are displayed so you can undo it.

Assignments and exams due today appear below the subject as labels. Select a label to open the corresponding task.

### Week

The Week view displays the Monday-to-Friday timetable, dates, highlights the current day and shows tasks associated with each day.

![Weekly timetable](../assets/screenshots/en/timetable-week.png)

## 5. Assignments and exams

Enter a title, select a subject, choose the type (Assignment or Exam), optionally link a note, set the due date and time, and select **Add**.

![Assignments and exams](../assets/screenshots/en/tasks.png)

- Select the circle to mark an item as complete. Completed items move to the bottom and appear dimmed.
- The status label indicates the time remaining: green (more than 24 hours), orange (less than 24 hours) and red (overdue).
- Select **+ Note** to create a linked note, or select the note label to open an existing linked note.

## 6. Notes

Filter notes by subject or choose **General**, then select **New note**. You can choose a colour, pin a note to the top and link it to a task.

![Notes](../assets/screenshots/en/notes.png)

Select a note to open its expanded view. Long notes are shortened in the card preview but can be read in full in the expanded view.

### Text formatting

| Type this | Result |
|---|---|
| `**text**` | Bold |
| `*text*` | Italic |
| `***text***` | Bold and italic |
| `__text__` | Underline |
| `==text==` | Highlight |
| `- item` | Bulleted list |
| `1. item` | Numbered list |
| Tab or two leading spaces | Indentation (up to 6 levels) |
| `https://...` | Clickable link |

## 7. Settings and timetable templates

Settings contains the initial configuration and additional options.

![Settings](../assets/screenshots/en/settings.png)

- **Export preset:** saves a `.json` file containing settings, subjects and timetable. Attendance, tasks and notes are not included. This is useful for sharing a timetable.
- **Import preset:** loads a `.json` file and **replaces the current data included in the template**. Back up your data first.
- **Clear schedule:** empties timetable slots but keeps subjects and attendance records.

![Template import and export](../assets/screenshots/en/templates.png)

## 8. Background operation and notifications (Windows)

On Windows, closing the main window hides the application in the system tray; it does not necessarily exit the program. Select the tray icon to reopen it. To exit completely, right-click the tray icon and choose **Salir** (the tray menu is currently in Spanish).

Only one application instance is allowed. If you launch it again while it is already running, the existing window is shown.

The application can start with Windows in the background. Task notifications are sent when a deadline is less than one day away, less than one hour away and when it becomes overdue. These notifications can work while the main window is hidden.

### Updates

Open **Settings → Check for updates**, then **Download and install** and **Install and restart**. After updating, the release notes are shown once. From version 1.2.0 or older, install the new version by hand.

In narrow windows the side menu shows only icons.

## 9. Your data and backups

Data is saved automatically in `krono_data.json` next to the executable. If that folder is not writable, the app uses `%APPDATA%\com.krono.control` on Windows.

The lower-left status indicator shows whether data has been saved or whether a disk error occurred.

To back up your data:
1. Exit the application.
2. Copy `krono_data.json` to a safe location.
3. Keep the backup private if it contains personal information.

To restore it, close the application and put the backup file back in the data directory.

The data format is compatible with the earlier Tauri version, so an existing `krono_data.json` may be reused.

## 10. Tips

- The quickest way to record an absence is **Schedule → Today**. The absence is associated with that class.
- Set the class duration to match your real lessons (for example, 50 minutes) so absence entries recorded in classes convert correctly to hours.
- Check the remaining allowance in Absences before deciding whether to miss a class.
- Press **Esc** to close a popup and **Enter** to confirm.

## 11. Frequently asked questions

**Will my data be deleted when I close the app?**  
No. Changes are saved automatically.

**Does the app need internet access?**  
No. It is only used to check for updates and release notes.

**Can I rename “Modules” or “Subjects”?**  
Yes. Change the subject label in Settings.

**The app does not open when I double-click it.**  
It may already be running in the system tray. Open it from the tray icon.

**Will a missed notification be sent again?**  
Each reminder milestone is sent once per task. Changing the due date reactivates the reminders.
