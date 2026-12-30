// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility {
            condition: TriggerCondition::SelfTurnedFaceUp,
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Union(&[
                    TargetRule::OTHER_CREATURE,
                    TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any),
                ]),
            ),
            program: &[
                Instruction::UpToTargets(AmountValue::ChosenX),
                Instruction::EXILE_LINKED,
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::ReturnLinkedExileToHand],
        ),
    ],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::White]),
            alternatives: &[],
            modifier: DisguiseCostModifier::X(std::num::NonZeroU8::MIN),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
