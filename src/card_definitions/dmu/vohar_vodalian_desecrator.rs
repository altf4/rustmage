const LOOT: ActivatedAbility = ActivatedAbility::tap(&[
    Instruction::draw(1),
    Instruction::DiscardRememberKinds(PlayerSet::Controller, 1),
    Instruction::IfDiscardedKinds {
        kinds: INSTANT_OR_SORCERY,
        skip: 2,
    },
    Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
    Instruction::gain_life(1),
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        LOOT,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[Instruction::GrantTargetedGraveyardCastWithExileReplacement],
            sorcery: true,
            ..LOOT
        },
    ],
    ..CardRules::EMPTY
};
