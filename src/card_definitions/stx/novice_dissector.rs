pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::Sacrifice,
                        any: &[CostMatch::OtherKinds(CREATURE_KIND)],
                    },
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};
