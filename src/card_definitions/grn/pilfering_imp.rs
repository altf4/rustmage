pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                .with_self_sacrifice(),
            one(TargetRule::OPPONENT),
            &[Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            }],
        )
    }],
    ..CardRules::EMPTY
};
