pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card::from_catalogue_id(12307),
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
