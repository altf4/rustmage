pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put a land from your hand onto the battlefield tapped.",
                targets: TargetPlan::NONE,
                program: &[Instruction::MayPutHandLand {
                    tapped: true,
                    skip: 0,
                }],
            },
            SpellMode {
                text: "Return a land from your graveyard to the battlefield tapped.",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 2,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[Instruction::ReturnTargets(ReturnSpec::OWNER.tapped())],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
