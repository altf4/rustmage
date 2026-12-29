// Pinned Oracle and complete XMage class.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        sorcery: true,
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            one(TargetRule::CREATURE),
            &[Instruction::Untap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};
