const ZOMBIE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
    predicate: &TargetPredicate::Subtype("Zombie"),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::dies(&[
            Instruction::may_pay(&[ResolutionCost::mana(ManaCost::BLACK)], 1),
            Instruction::ReturnSourceFromFirstPublicZoneToHand,
        ]),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::Filtered {
                    base: &ZOMBIE,
                    predicate: &TargetPredicate::OtherThanSource,
                },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[
                Instruction::may_pay(&[ResolutionCost::generic(AmountValue::ChosenX)], 1),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
    ],
    ..CardRules::EMPTY
};
