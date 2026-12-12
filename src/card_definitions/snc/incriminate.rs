// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Grouped {
                base: &TargetRule::Creature,
                constraint: TargetGroupConstraint::SameController,
            },
            min: 2,
            max: 2,
        }),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeAmongTargetGroup(0),
            players: PlayerSet::TargetController,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
