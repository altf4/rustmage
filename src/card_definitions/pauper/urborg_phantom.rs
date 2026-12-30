pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
        &[Instruction::PreventCombatDamageFromAndTo(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
