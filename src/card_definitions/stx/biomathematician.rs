pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card::from_catalogue_id(5347), 1),
            Instruction::put_group_counters(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    subtype: Some("Fractal"),
                    ..CreatureFilter::YOURS
                }]),
                CounterKind::PlusOne,
                1,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
