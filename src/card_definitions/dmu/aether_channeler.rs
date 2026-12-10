pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Create a 1/1 white Bird creature token with flying.",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokens {
                    token: Card::from_catalogue_id(5237),
                    amount: 1,
                    tapped: false,
                }],
            },
            SpellMode {
                text: "Return another target nonland permanent to its owner's hand.",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: -1,
                    other: true,
                    nonland: true,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[Instruction::ReturnToHand],
            },
            SpellMode {
                text: "Draw a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
