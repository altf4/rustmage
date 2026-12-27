const BONUS: ChosenModifier = ChosenModifier {
    kind: EntryChoiceKind::CreatureType,
    other: false,
    stats: Stats {
        power: 1,
        toughness: 1,
    },
    source_counter: None,
};
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ChosenModifier(BONUS),
            StaticAbilityFragment::ChosenTypeKeywordsWithCitysBlessing(Keywords::VIGILANCE),
        ],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
