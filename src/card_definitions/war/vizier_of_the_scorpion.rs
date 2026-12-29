// Direct typed behavior from the pinned Oracle and XMage sources.
const ZOMBIE_TOKENS: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        subtype: Some("Zombie"),
        tokens: Some(true),
        ..CreatureFilter::YOURS
    },
    Keywords::DEATHTOUCH,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(ZOMBIE_TOKENS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::amass(&["Zombie"], 1),
        ],
    }],
    ..CardRules::EMPTY
};
