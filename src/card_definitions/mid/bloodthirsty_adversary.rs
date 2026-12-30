pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::PayRepeatedManaReflexive {
            ability: 1,
            unit: ManaCost::with_symbols(2, &[ChoiceColor::Red]),
        }]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Object(ObjectTarget {
                    kinds: INSTANT_OR_SORCERY,
                    max_mana: 3,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
            ),
            program: &[
                Instruction::UpToTargets(AmountValue::ChosenX),
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::ExileTargetsCopyCastFree,
            ],
        },
    ],
    ..CardRules::EMPTY
};
