pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(1)]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::BLUE)],
    )],
    ..CardRules::EMPTY
};
