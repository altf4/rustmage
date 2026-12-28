// Direct Oracle and pinned XMage behavior; remains gated until rules validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[
            Instruction::Counter,
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Behold,
            filter: SacrificeFilter {
                subtype: Some("Jace"),
                ..SacrificeFilter::ANY
            },
        }),
        additional_mana_alternative: Some(ManaCost {
            colored: [0; 6],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
