// Kindred is also a card type, even though it is absent from the reminder text.
const CARD_TYPES: u16 = 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128 | 256;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 10,
                count: LibrarySelectionCount::DistinctCardTypes(CARD_TYPES),
                filter: LibrarySelectionFilter::Any,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(10),
            destination: LibraryPickDestination::Hand,
            public: true,
            maximum_mana_value: None,
        })],
    }],
    ..CardRules::EMPTY
};
