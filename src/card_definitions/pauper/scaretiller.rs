pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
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
                targets: one(TargetRule::in_your_graveyard(LAND_KIND)),
                program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
