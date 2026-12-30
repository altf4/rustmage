// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        enters_under_opponent_control: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "Your life total becomes 4.",
                    &[Instruction::SetPlayersLife {
                        players: PlayerSet::Controller,
                        value: ResolvedStatValue::Fixed(4),
                    }],
                ),
                SpellMode::untargeted(
                    "Discard your hand.",
                    &[Instruction::discard_hand(PlayerSet::Controller)],
                ),
                SpellMode::untargeted(
                    "Each opponent creates five 2/2 black Zombie creature tokens.",
                    &[Instruction::CreateTokens {
                        players: PlayerSet::Opponent,
                        token: Card::from_catalogue_id(5258),
                        amount: AmountValue::Fixed(5),
                        tapped: false,
                    }],
                ),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    ..CardRules::EMPTY
};
