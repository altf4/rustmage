const BIRD: Card = Card::from_catalogue_id(5237);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: BIRD,
            amount: AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                Keywords::DEFENDER,
            )),
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::CreatureWithKeyword(
                Keywords::DEFENDER,
            )),
            &[Instruction::create_tokens(BIRD, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
