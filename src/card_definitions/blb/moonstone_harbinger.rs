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
            Instruction::affect_group(
                BATS,
                BattlefieldGroupEffect::Grow {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                },
            ),
            Instruction::affect_group(BATS, BattlefieldGroupEffect::Grant(Keywords::DEATHTOUCH)),
        ],
    }],
    ..CardRules::EMPTY
};
