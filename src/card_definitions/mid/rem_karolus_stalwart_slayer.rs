const PREVENT: ReplacementSpec = ReplacementSpec::PreventSpellDamageToYouOrOtherPermanent;
const ADD: ReplacementSpec = ReplacementSpec::SpellDamageToOpponentPlus(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(1, ADD)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[PREVENT, ADD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
