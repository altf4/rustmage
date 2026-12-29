// Authored from pinned Oracle and full XMage source; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            &[
                Instruction::DESTROY,
                Instruction::DrawIfTargetLegendaryKind(32),
            ],
        )
    }],
    ..CardRules::EMPTY
};
