pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantedPlayerCastsNonfirstOrCopiesSpell,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(PlayerSet::EventPlayer, 2)],
    }],
    ..CardRules::EMPTY
};
