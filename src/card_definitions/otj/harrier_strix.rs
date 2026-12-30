pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PERMANENT),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
