pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::ControlledBy {
                players: PlayerSet::Opponent,
                kinds: 0,
            },
            predicates: &[TargetPredicate::Subtype("Wall")],
            effect: BattlefieldGroupEffect::Destroy,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksUnlessDefenderControlsSubtypes(&["Wall"]),
            &[Instruction::damage_group(
                BattlefieldGroup::ControlledCreaturesWithoutKeyword {
                    players: PlayerSet::EventPlayer,
                    keyword: Keywords::FLYING,
                },
                AmountValue::Fixed(2),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
