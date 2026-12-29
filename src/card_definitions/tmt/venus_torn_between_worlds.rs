// Direct typed behavior from full Oracle and complete pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDamaged,
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::DamageReceivedAmount,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS,
                    qualification: DamageQualification::Counter,
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Blue],
                    ))],
                    1,
                ),
                Instruction::draw(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
