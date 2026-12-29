pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::DamageLifeFloorThisTurn,
    ])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White; 2]))
            },
            &[Instruction::SetPlayersLife {
                players: PlayerSet::Controller,
                value: ResolvedStatValue::Fixed(10),
            }],
        )
    }],
    ..CardRules::EMPTY
};
