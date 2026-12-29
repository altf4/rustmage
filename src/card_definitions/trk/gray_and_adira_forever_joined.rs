// Oracle and official Star Trek release notes; no pinned XMage class exists.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::NoncreatureSpellsCastThisTurn,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::CreateCopyWithExceptionsAndTemporaryKeywordsAndDelayedSacrifice {
                exceptions: CopyExceptions {
                    remove_legendary: true,
                    ..CopyExceptions::NONE
                },
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
