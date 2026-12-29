// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            &[BattlefieldFilter::YOUR_CREATURE],
            BattlefieldGroupEffect::Untap {
                power: 0,
                toughness: 0,
                keywords: Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            },
        )],
    ),
    ..CardRules::EMPTY
};
