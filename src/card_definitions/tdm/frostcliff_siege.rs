// Directly authored from the complete pinned Oracle and XMage implementation.
const GRANT: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::YOURS,
    Keywords::TRAMPLE.union(Keywords::HASTE),
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::EntryMode(1),
        StaticAbilityFragment::KeywordGrant(GRANT),
        StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Jeskai", "Temur"])),
        entry_mode_triggers: &[(0, 0)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
