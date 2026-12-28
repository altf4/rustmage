pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5569), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentWithSubtypeDies("Angel"),
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
