const BIRD: Card = Card::from_catalogue_id(5237);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensScaled {
                token: BIRD,
                amount: AmountValue::ControlledCreatureKeywordCount(Keywords::DEFENDER),
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherFilteredEntersYou(
                EntryPredicate::CreatureWithKeyword(Keywords::DEFENDER),
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: BIRD,
                amount: 1,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
