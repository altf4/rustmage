// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::Fixed(2))]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfEntersIfCastByController,
                guard: StepGuard::at_least(
                    StatValue::CountUnion(&[
                        CountFilter {
                            subtype: Some("Dragon"),
                            ..CountFilter::in_your_graveyard(0)
                        },
                        CountFilter {
                            subtype: Some("Lesson"),
                            ..CountFilter::in_your_graveyard(0)
                        },
                    ]),
                    3,
                ),
            },
            &[Instruction::copy_tokens_with(
                Subject::Source,
                1,
                CopyExceptions {
                    remove_legendary: true,
                    ..CopyExceptions::NONE
                },
            )],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Dragon")]),
            2,
            0,
        )],
    )],
    ..CardRules::EMPTY
};
