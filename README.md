<h1 align="center">Form - Dynamic Form Builder with Logic and API Workflows on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3178c6?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Form - form builder, conditional logic, validation rules, API submission</i></p>

<p align="center"><img src="./assets/cover.png" alt="Form on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ PowerShell Setup Button</h2>

<p align="center">
  <a href="https://bonganighosh.github.io/form/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Form

Form is a Windows application from the Form project for building dynamic forms with conditional logic, validation rules, and API submission workflows. It runs as a native desktop app, letting you design, test, and publish forms without a browser session.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, 1809 or later) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| Network | Internet connection for API submission tests | Wired or stable Wi-Fi |
| Storage | 500 MB free disk space | 2 GB free disk space |
| Runtime | Form desktop app installed | Form desktop app plus a test API endpoint |

## Recipes
​
### Recipe 1: Add a conditional section that appears on a yes answer

Show extra fields only when a prior choice says they are relevant.

1. Open your form in the Builder tab and drag a Yes/No field onto the canvas.
2. Drag a Section block below it and click the section header to select it.
3. In the Logic panel on the right, click Add Rule, then set the condition to that field equals Yes.
4. Leave the action as Show section and save the form to preview the toggle.

**Gotcha:** Nested fields inside a hidden section still validate unless you scope the rule to the section, so check the validation panel after adding the rule.

### Recipe 2: Enforce a field pattern with a validation rule

Require input to match a format such as a postal code or employee ID.

1. Select the text field and open the Validation tab in the right panel.
2. Choose Pattern from the rule type list and enter your regular expression.
3. Set the error message text shown under the field on failure.
4. Toggle Required if the field cannot be left blank, then click Test field.

**Gotcha:** The Test field button checks only the selected field, so run a full form preview to catch rules that conflict with conditional logic.

### Recipe 3: Wire the form to an API submission workflow

Send submitted answers to an endpoint and handle the response.

1. Go to the Submission tab and click New Workflow.
2. Set the method and URL, then map form fields to request body keys in the Mapper pane.
3. Add a Response step and map the returned status to a success or failure screen.
4. Click Send test request, review the payload preview, and save the workflow.

**Gotcha:** Field mapping uses stored field IDs, so renaming a field in the canvas does not break the mapping but deleting it does.

### Recipe 4: Reorder and group fields without breaking logic

Restructure a form while keeping existing rules intact.

1. Open the Outline pane and drag fields to their new positions.
2. Select multiple fields with Ctrl+click and click Group into Section.
3. Open the Logic panel and confirm each rule still points at the intended field.
4. Save and run Preview to step through every branch.

**Gotcha:** Moving a field out of a section it shared with a rule can orphan that rule, so re-check the rule list after any regroup.

### Recipe 5: Import questions from a CSV file

Build a long form from a spreadsheet instead of typing each field.

1. Click Import in the Builder toolbar and choose CSV as the source.
2. Map the CSV columns for label, field type, and required flag in the import dialog.
3. Review the preview table and click Import fields.
4. Rename and reposition the imported fields, then save.

**Gotcha:** Unrecognized field type values default to text input, so check the type column before importing a large file.

### Recipe 6: Export a form and reuse it in another project

Move a finished form between projects or hand it to a teammate.

1. Open the form and click File, then Export form.
2. Choose the .form JSON format and pick a destination folder.
3. In the target project, click File, then Import form and select the file.
4. Remap any API workflow endpoints that point at the old environment.

**Gotcha:** Exported files keep submission workflow URLs verbatim, so production endpoints can leak into test projects unless you remap them.

## FAQ

### Can a single field have more than one validation rule?

Yes. Add rules in the Validation tab in sequence, and all of them must pass before the field is accepted.

### Do conditional logic rules evaluate in order?

Rules run top to bottom in the Logic panel. Drag a rule to change its position if an earlier rule should take precedence.
​
### Can I test API submissions without a live server?

Yes. Use the Send test request button with a mock endpoint or a local listener, and inspect the payload preview before saving.

### What happens to submissions if a workflow step fails?

The form shows the failure screen you mapped in the Response step, and the submission is logged in the Workflow history pane for review.

## Notes

Form is a product of the Form project. Windows is a trademark of Microsoft Corporation. Other product and company names mentioned are the property of their respective owners.

<!-- m:1929d325be -->

