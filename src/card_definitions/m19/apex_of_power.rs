// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(7),
                result: LibraryExile::Grant(ExileGrant::cast(ExileWindow::ThisTurn)),
            },
            Instruction::IfCastFromOwnHand { skip: 1 },
            Instruction::AddMana(ManaProduction::any_color(10)),
        ],
    ),
    ..CardRules::EMPTY
};
