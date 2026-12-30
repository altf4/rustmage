// Complete printed obligations from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[
            Instruction::EXILE,
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(
                    SacrificeFilter::ARTIFACT_OR_CREATURE,
                )),
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};
