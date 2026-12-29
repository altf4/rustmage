// Canonical reprint body; named choices qualify one exact acquired ability.
const MODES: &[&str] = &["Mardu", "Jeskai"];
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::EntryMode(0),
        StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledPermanentAttack,
            condition: StatValue::Fixed(1),
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::CreateTokensWithTemporaryKeywords {
            token: Card(5324),
            amount: AmountValue::Fixed(1),
            keywords: Keywords::LIFELINK.union(Keywords::HASTE),
        }],
    )],
    static_groups: GROUPS,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(MODES)),
        entry_mode_triggers: &[(0, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
