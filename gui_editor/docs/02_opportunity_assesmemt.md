# Opportunity assesment

## Introduction

### Purpose

### Vocabulary

- HoQ - House of Quality.
- QFD - Quality Function Deployment

### References

- Overview of Software Architecture Documentation consists of: ../../docs/SoftwareArchitectureDocumentationOverview.md

## QFD - Room 1 - Voice of the stakeholders

### Voice of the Customer

- GEDT-Voice-Customer-1: Multi screen support, to make it easier to get an overview. The screens are connected, so selecting something on one screen will affect the content on the other screens.
  - Screens or windows.
- GEDT-Voice-Customer-2: Have an edit mode, where aspects of the architecture can be entered.
- GEDT-Voice-Customer-3: Have a view mode, where the user can use the app to get an understanding of the architecture.
- GEDT-Voice-Customer-4: be able to split the window into multiple panes so multiple aspects of the architecture can be viewed at the same time.
- GEDT-Voice-Customer-5: TODO how to handle having e.g. ETCD1-3 as components in a diagram?
- GEDT-Voice-Customer-6: Type of Edit views
  - Component
  - Viewpacket
  - Diagram
    - Context diagram
    - decomposition
    - uses
    - client-server
    - deployment
    - installation
- GEDT-Voice-Customer-7: Save in common storage format (currently XML)
- GEDT-Voice-Customer-8: Automatic save every x minutes
  - Probably every 1 minutes as native app.
- GEDT-Voice-Customer-9: Implement as native app
  - On linux
- GEDT-Voice-Customer-10: Implement as web-app
- GEDT-Voice-Customer-11: When editing diagrams make it easy to find the components that I want to add to the diagram.
- GEDT-Voice-Customer-12: Have a view that shows the combined information of a component. Show all viewpackets where the component is the primary.
- GEDT-Voice-Customer-13: TODO do I want a view where I can also see all the viewpackets where the component is mentioned but the component is not the primary.
- GEDT-Voice-Customer-14: Maybe much later support the app as a microservice solution for company wide use.
- GEDT-Voice-Customer-15: Support multiple projects including components from multiple projects in the same view display.
- GEDT-Voice-Customer-16: Support referencing components in one project in a viewpacket in another project.
  - e.g. One project is the core AWS and another project could be the telemetry, where the telemetry references e.g. accounts in the AWS project.
- GEDT-Voice-Customer-17: be able to filter on e.g. API in the ClientServer primary diagram.

### Voice of the Developer

- GEDT-Voice-Developer-1: Project data are stored in xml files on the designated storage system.
- GEDT-Voice-Developer-2: Project data is currently held in memory in a mem based sqlite DB, for ease of search and update.
- GEDT-Voice-Developer-3: When handeling multiple projects, each project is stored in their own XML file.
- GEDT-Voice-Developer-4: Use rust as the programming language.
- GEDT-Voice-Developer-5: Use egui for development since it supports both native and web applications.

### Voice of the business

- GEDT-Voice-Business-1: Start with the native linux application first.
- GEDT-Voice-Business-2: Project files come from other people and tools, for example aws2xml, so a crafted file must not harm my machine.
- GEDT-Voice-Business-3: Text from a project file must never run as code in my browser when the web app shows it.
- GEDT-Voice-Business-4: Project files hold sensitive details such as AWS account IDs, so project data must stay on my machine.
- GEDT-Voice-Business-5: The web app is local only, for one user, without authentication (decision 2026-11-22).


### Gemba

#### Manually adding a new component.

- Open the xml file
- Copy the template Component xml structure, from the comment at the end of the component list
- paste the structure above the comment.
- Increment the Number in the comment
- Copy the number and paster it into the new component entry id.
- Fill out the component structure.
- Move the component into the alphabetical place in the component list.

#### Adding a viewpacket

#### Adding a deployment diagram to a viewpacket

### Voice of the Employee

### Voice of the Investor

### Voice of the Suppliers

### Voice of the Sub-contractors

### Voice of the Regulator

### Voice of the Environment

### Voice of the Community

## QFD - Room 2 - Competition