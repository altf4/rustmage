// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                    ..ActivationCost::mana_and_tap(generic(1))
                },
                &[
                    Instruction::draw(1),
                    Instruction::put_counters(Subject::Source, CounterKind::Soul, 1),
                ],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::SourceCounterQuantity(CounterKind::Soul),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
