// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                1,
            ),
            Instruction::GrantExiled(ExileGrant {
                payment: ExilePayment::AnyType,
                ..ExileGrant::play(ExileWindow::ThisTurn)
            }),
        ],
    )],
    ..CardRules::EMPTY
};
