const LOOT: ActivatedAbility = ActivatedAbility::tap(&[
    Instruction::draw(1),
    Instruction::Discard {
        players: PlayerSet::Controller,
        amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
        remember: Some(DiscardResult::Kinds),
    },
    Instruction::IfDiscardedKinds {
        kinds: INSTANT_OR_SORCERY,
        skip: 1,
    },
    Instruction::lose_and_gain_life(1),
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
