const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};
const ABILITIES: Keywords = Keywords::LIFELINK;
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(BONUS),
        StaticAbilityFragment::AttachmentKeywords(ABILITIES),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::enters(&[Instruction::Learn])],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
