pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Wolf", "Werewolf"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Wolf"),
            },
            TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Werewolf"),
            },
        ])),
        &[
            Instruction::ActivationXWithMinimum {
                symbols: 1,
                minimum: 0,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::ChosenX,
                power: 1,
                toughness: 0,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
