pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Brave the Stench",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[Instruction::Grow {
                    subject: Subject::Targets,
                    power: -1,
                    toughness: -1,
                }],
            },
            SpellMode {
                text: "Search the Body",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokens {
                    token: Card::from_catalogue_id(5302),
                    amount: 1,
                    tapped: false,
                }],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
