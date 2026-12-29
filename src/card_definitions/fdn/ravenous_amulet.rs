// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                    ..ActivationCost::mana(generic(1))
                },
                &[
                    Instruction::draw(1),
                    Instruction::put_counters(Subject::Source, CounterKind::Soul, 1),
                ],
            )
        },
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::SourceCounterQuantity(CounterKind::Soul),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
