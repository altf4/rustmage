// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NonmanaBattlefieldAbilityActivatedBy {
            relation: CastRelation::Opponent,
            kinds: CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::EventPlayer, 2)],
    }],
    ..CardRules::EMPTY
};
