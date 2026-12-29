const SOLO: KeywordGrant = KeywordGrant {
    condition: Some(StatValue::Not(&StatValue::OtherAttackingCreatureCount)),
    requires_life_gain: false,
    filter: CreatureFilter {
        attacking: true,
        ..CreatureFilter::YOURS
    },
    source_only: true,
    own_turn: false,
    keywords: Keywords::CANT_BE_BLOCKED,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::VentureIntoDungeon(&[
            Card::from_catalogue_id(8693),
            Card::from_catalogue_id(8694),
            Card::from_catalogue_id(8695),
        ])],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(SOLO)],
    }],

    ..CardRules::EMPTY
};
