// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::spell(INSTANT_OR_SORCERY),
            TargetRule::Ability {
                controller: CastRelation::Any,
                triggered_only: true,
            },
        ])),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        web_slinging_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
