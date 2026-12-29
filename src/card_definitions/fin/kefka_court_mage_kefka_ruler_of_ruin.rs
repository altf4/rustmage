pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::DiscardThenDrawForTypes {
            players: PlayerSet::Each,
            amount: 1,
        }],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(8)),
            &[
                Instruction::sacrifice(PlayerSet::Opponent, SacrificeFilter::ANY, 1),
                Instruction::TransformSource,
            ],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
