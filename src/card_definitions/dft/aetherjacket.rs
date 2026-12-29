// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::Object(ObjectTarget {
                kinds: ARTIFACT_KIND,
                other: true,
                ..ObjectTarget::ANY
            })),
            &[Instruction::DESTROY],
        )
    }],
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    ..CardRules::EMPTY
};
