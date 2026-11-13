# id: TMT-045
# type: feature
# status: done


Feature: Generate only on a newly created track

  Generating replaced whatever map was open, including a loaded map or a replay's map.
  A New track menu now creates an empty Stadium map (built on a base from the replay folder),
  and Generate is offered only while the open map is one created that way or generated.

  Scenario: Loaded map cannot be generated over
    Given a map file or a replay's map is open in the Map Editor
    When I look at the toolbar
    Then New track is offered and Generate is not

  Scenario: Create then generate
    Given a replay folder is chosen
    When I choose New track and Create
    Then an empty Stadium map named New track opens for editing
    And Generate is offered and replaces it with a generated track

  Scenario: Re-roll a generated track
    Given a generated track is open
    When I generate again with another seed
    Then the generated track is replaced

# Subtasks
- [x] New track menu creates an empty map from the replay folder's base
- [x] Generate shown only for created or generated maps
- [x] tmgen library test writes an empty track
- [x] Try New track, Create, and Generate in the app
