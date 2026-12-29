const SKELETON_PIRATE: Card = Card::from_catalogue_id(5577);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Skeleton"),
                Keywords::HASTE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS.with_subtype("Skeleton")],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(SKELETON_PIRATE, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::DescendedThisTurn, 1),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[
                Instruction::may_pay_life(1, 1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
