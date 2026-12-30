pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black],
    ))],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Discard,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
                TargetRelation::DamagedPlayer,
            )),
            program: &[Instruction::DESTROY],
        },
    ],
    ..CardRules::EMPTY
};
