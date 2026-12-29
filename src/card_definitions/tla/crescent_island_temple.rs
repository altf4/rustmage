// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5709),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Shrine"),
                    ..CountFilter::controlled(0)
                })),
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Shrine"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5709), 1)],
        },
    ],
    ..CardRules::EMPTY
};
