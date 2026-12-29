// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::surveil(3)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::DelayNextCreatureSpell { ability: 3 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::ChooseCardName { nonland: false },
                Instruction::ScheduleNamedCombatDamageTrigger { ability: 4 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedSpellCastCreature,
            &[Instruction::CopyCapturedSpell {
                count: SpellCopyCount::Fixed(1),
                retarget: false,
                modification: CapturedSpellModification::Nonlegendary,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
