// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        ),
        TriggeredAbility::enters(&Instruction::may_discard_to_draw(1, 1)),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::TAP
        },
        &[
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 1)),
            Instruction::Reflexive { ability: 0 },
        ],
    )],
    ..CardRules::EMPTY
};
