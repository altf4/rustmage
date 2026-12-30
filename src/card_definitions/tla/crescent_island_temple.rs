// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5709),
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Shrine"),
                ..CountFilter::controlled(0)
            })),
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Shrine"])),
            &[Instruction::create_tokens(Card(5709), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
