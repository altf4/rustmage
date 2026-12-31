pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksDefendingPlayer,
        &[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::EventPlayer,
                kinds: CREATURE_KIND,
            },
            BattlefieldGroupEffect::Tap,
        )],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        origin: ActivationOrigin::Exile,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(3, &[ChoiceColor::Black, ChoiceColor::Green]),
                    ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
                ],
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]))
            },
            &[Instruction::ReturnExiledSourceTapped],
        )
    }],
    ..CardRules::EMPTY
};
