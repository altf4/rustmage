pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificePermanents(3),
            filter: SacrificeFilter::CREATURE,
        }),
        flashback_cost: Some(ManaCost::ZERO),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
