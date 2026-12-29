pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
        }],
    )],
    ..CardRules::EMPTY
};
