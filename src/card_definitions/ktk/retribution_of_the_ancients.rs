pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveChosenXPermanentCounters {
                    amount: None,
                    kind: CounterKind::PlusOne,
                    bearer_kinds: CREATURE_KIND,
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -1,
            toughness: -1,
            amount: AmountValue::ChosenX,
        }],
    )],
    ..CardRules::EMPTY
};
