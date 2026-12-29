// Direct typed behavior from the paired Oracle and pinned XMage sources.
const BASIC: SearchSpec = SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SearchScaled {
            spec: BASIC,
            maximum: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Shrine"),
                ..CountFilter::controlled(0)
            })),
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Shrine"])),
            &[Instruction::search(BASIC)],
        ),
    ],
    ..CardRules::EMPTY
};
