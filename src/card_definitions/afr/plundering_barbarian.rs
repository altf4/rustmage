pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Smash the Chest",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 16,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[Instruction::Destroy],
            },
            SpellMode {
                text: "Pry It Open",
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
