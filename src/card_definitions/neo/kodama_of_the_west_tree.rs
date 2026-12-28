const GRANT: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ModifiedCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::TRAMPLE,
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::LiveKeywords(0, GRANT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter::YOURS,
                qualification: DamageQualification::Modified,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            1,
            true,
        ))],
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        live_static_effects: &[GRANT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
