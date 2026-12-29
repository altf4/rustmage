// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::RevealTopMoveIfPermanent],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Green,
                2,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 2,
                    toughness: 2,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
