pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Draw and then discard",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::Draw(PlayerSet::Controller, 1),
                    Instruction::Discard(PlayerSet::Controller, 1),
                ],
            },
            SpellMode {
                text: "Shuffle up to four cards of mana value at least three from your graveyard into your library",
                targets: TargetPlan::Single(TargetSpec {
                    rule: TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 3,
                        max_mana: u32::MAX,
                    },
                    min: 0,
                    max: 4,
                }),
                program: &[Instruction::ShuffleGraveyardTargetsIntoControllerLibrary {
                    cards_group: 0,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
