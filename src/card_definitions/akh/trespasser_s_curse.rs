// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersUnderEnchantedPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    }],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
