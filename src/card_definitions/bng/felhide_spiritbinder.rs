pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesUntapped,
            targets: one(TargetRule::OTHER_CREATURE),
            program: &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        1,
                        &[ChoiceColor::Red],
                    ))],
                    1,
                ),
                Instruction::CreateTemporaryCopiesOfEachTarget {
                    exceptions: CopyExceptions {
                        add_card_types: ENCHANTMENT_KIND,
                        ..CopyExceptions::NONE
                    },
                    keywords: Keywords::HASTE,
                    exile_ability: 1,
                },
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};
