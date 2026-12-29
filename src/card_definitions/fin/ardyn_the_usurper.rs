pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Demon"),
                ..CreatureFilter::YOURS
            },
            Keywords::MENACE
                .union(Keywords::LIFELINK)
                .union(Keywords::HASTE),
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[Instruction::ExileAndCopyCreatureAs {
            base: (5, 5),
            color: ChoiceColor::Black,
            subtype: "Demon",
        }],
    }],
    ..CardRules::EMPTY
};
