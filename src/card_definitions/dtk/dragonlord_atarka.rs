pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            5,
            TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND),
        ),
        program: &[Instruction::DamageDivided {
            total: AmountValue::Fixed(5),
            remember_creatures: false,
        }],
    }],
    ..CardRules::EMPTY
};
