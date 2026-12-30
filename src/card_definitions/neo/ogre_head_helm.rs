pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &ActivatedAbility::reconfigure(generic(3)),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 2)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::SourceOrEquippedCreature,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeCombatDamageDealer,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(2),
            },
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::draw(3),
        ],
    )],
    ..CardRules::EMPTY
};
