const HIT: &[Instruction] = &[Instruction::damage_players(PlayerSet::Opponent, 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule::OTHER_CREATURE_DIES),
            HIT,
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield,
            HIT,
        ),
        TriggeredAbility::untargeted(TriggerCondition::CreatureCardLeavesYourGraveyard, HIT),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        &[Instruction::mill(PlayerSet::Each, 1)],
    )],
    ..CardRules::EMPTY
};
