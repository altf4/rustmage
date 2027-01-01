pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::OTHER_CREATURE_DIES),
        &[Instruction::scry(1)],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLACK),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEATHTOUCH,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HEXPROOF,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
