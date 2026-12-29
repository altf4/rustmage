// Full pinned Oracle and XMage rules; both faces remain gated.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::CounterKeywords(
        CounterGrant::plus_one(Keywords::VIGILANCE),
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: GROUPS,
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5456)),
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
