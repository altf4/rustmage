// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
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
