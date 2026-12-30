// Each face is ordinary typed behavior; physical identity remains canonical.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::PROWESS],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Red],
            )),
            &[Instruction::TransformSource],
        )
    }],
    ..CardRules::EMPTY
};
