pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::create_tokens(Card::from_catalogue_id(5412), 2)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green; 2])),
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
                    predicate: &TargetPredicate::Subtype("Wolf"),
                },
                TargetRule::Filtered {
                    base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
                    predicate: &TargetPredicate::Subtype("Werewolf"),
                },
            ])),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[Instruction::Fight {
            source: 0,
            recipient: 1,
        }],
    )],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
