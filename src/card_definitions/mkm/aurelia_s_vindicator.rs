// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfTurnedFaceUp,
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Union(&[
                    TargetRule::OTHER_CREATURE,
                    TargetRule::graveyard(1, TargetRelation::Any),
                ]),
            ),
            program: &[
                Instruction::UpToTargets(AmountValue::ChosenX),
                Instruction::ExileTargetsLinkedToSource,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToHand],
        },
    ],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 3,
            },
            alternatives: &[],
            modifier: DisguiseCostModifier::X(std::num::NonZeroU8::MIN),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
