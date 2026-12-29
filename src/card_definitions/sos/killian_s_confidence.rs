// The graveyard trigger pays one hybrid mana, then follows its exact source incarnation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::draw(1),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
        },
        &[
            Instruction::MayPayManaAlternatives {
                costs: &[
                    ManaCost::with_symbols(0, &[ChoiceColor::White]),
                    ManaCost::with_symbols(0, &[ChoiceColor::Black]),
                ],
                skip: 1,
            },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    )],
    ..CardRules::EMPTY
};
