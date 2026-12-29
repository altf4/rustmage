const BATS: &[BattlefieldFilter] = &[BattlefieldFilter {
    subtype: Some("Bat"),
    ..BattlefieldFilter::YOURS
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::LifeGainedOrLostOwnTurn),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_group(BattlefieldGroup::Matching(BATS), 1, 0),
            Instruction::grant_group(BattlefieldGroup::Matching(BATS), Keywords::DEATHTOUCH),
        ],
    }],
    ..CardRules::EMPTY
};
