// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                true,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::DelayNextCreatureSpell { ability: 3 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::If {
                    guard: StepGuard::ControlsGreatestCreaturePower,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedSpellCastCreature,
            &[Instruction::AddCastEntryCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
