const EQUIPPED: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EquippedCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::LiveKeywords(0, EQUIPPED)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colorless(2),
            quality: &ManaQuality::restricted(
                ManaRestriction::ArtifactSpellOrBattlefieldArtifactActivation,
            ),
        },
    )])],
    static_groups: GROUPS,
    extras: &CardExtras {
        live_static_effects: &[EQUIPPED],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
