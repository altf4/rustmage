// Direct typed rules from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
            one(TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::RemoveCreatureCounter(CounterKind::PlusOne),
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
