pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("Forest"),
                1,
                true,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::DEATHTOUCH,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
