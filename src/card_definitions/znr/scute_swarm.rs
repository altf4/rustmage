const INSECT: Card = Card::from_catalogue_id(5249);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                minimum: 6,
                skip: 2,
            },
            Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 1,
            },
            Instruction::Skip(1),
            Instruction::CreateTokens {
                token: INSECT,
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
