// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::tap(&[Instruction::ReduceColoredSpellCostsThisTurn {
            colors: colors::BLACK | colors::RED,
            amount: AmountValue::LifeLostThisTurn,
        }])
    }],
    ..CardRules::EMPTY
};
