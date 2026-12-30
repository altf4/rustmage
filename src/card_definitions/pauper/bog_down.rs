pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::Skip(1),
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificePermanents(2),
            filter: SacrificeFilter::LAND,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
