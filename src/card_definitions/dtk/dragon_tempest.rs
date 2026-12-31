pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::CreatureWithKeyword(Keywords::FLYING)),
            &[Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::HASTE,
            }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Dragon"])),
            targets: one(TargetRule::Any),
            program: &[Instruction::DamageByObject {
                actor: DamageActor::Event(AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Dragon"),
                    ..CountFilter::controlled(0)
                }))),
                players: None,
            }],
        },
    ],
    ..CardRules::EMPTY
};
