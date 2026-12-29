// Pinned XMage: modal impulse play through your next turn or universal damage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Come in Peace — Exile the top two cards of your library. Until the end of your next turn, you may play those cards.",
            targets: TargetPlan::NONE,
            program: &[Instruction::exile_and_play_through_next_turn(2)],
        },
        SpellMode {
            text: "Shoot to Kill — Encounter the Unknown deals 2 damage to each creature and each player.",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Each),
                    target_amount: 0,
                },
            )],
        },
    ]),
    ..CardRules::EMPTY
};
