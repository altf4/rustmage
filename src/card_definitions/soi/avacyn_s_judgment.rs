pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::up_to(usize::MAX, TargetRule::Any)),
        &[Instruction::DamageDivided {
            total: AmountValue::MadnessXOr(2),
            remember_creatures: false,
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCastWithX(ManaCost::RED)],
    )],
    ..CardRules::EMPTY
};
