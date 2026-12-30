pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::connive(Subject::Source, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Discarded {
                relation: CastRelation::You,
                one_or_more: true,
            },
            &[Instruction::ExileGraveyardArrival {
                from: TriggerObject::Event,
                result: ArrivalExile::Link,
            }],
        ),
        TriggeredAbility::dies(&[Instruction::ReturnLinkedExileToHand]),
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Blue],
            ),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
