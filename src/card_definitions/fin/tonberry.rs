// Direct typed behavior from the pinned Oracle and XMage sources.
const KNIFE: KeywordGrant =
    KeywordGrant::source(Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH)).during_your_turn();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    entry: EntryTapped::Always,
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 1,
        loyalty: 0,
        lore: 0,
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KNIFE)],
    }],
    ..CardRules::EMPTY
};
