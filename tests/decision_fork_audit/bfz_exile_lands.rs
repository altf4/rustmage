use super::*;

#[test]
fn exiled_lands_replay_selects_public_cards_from_the_target_players_full_exile() {
    const PRIOR_EXILES: CardRules = spell(&[
        Instruction::ExileTopLibrary {
            players: PlayerSet::Opponent,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Only,
        },
        Instruction::ExileLibraryTopLinkedFaceDownLook {
            player: PlayerSet::Opponent,
            amount: 1,
        },
    ]);
    const DEPLOY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Targeted,
                    amount: AmountValue::Fixed(4),
                    result: LibraryExile::Only,
                },
                Instruction::PutTargetPlayersExiledLandsOntoBattlefield,
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut trial = Deal::new(&["Opt", "Divination"])
        .other_top(&["Mountain", "Wastes", "Plains", "Shock", "Swamp"])
        .rules("Opt", &PRIOR_EXILES)
        .rules("Divination", &DEPLOY)
        .start(&mut audit);
    trial.resolve("Opt");
    trial.cast("Divination", Some(Target::Player(P1)));
    trial.pass();
    assert_eq!(trial.kind(), K::MilledSelection);

    let select = |name| Action::SelectMilled {
        object: trial.game().object_ref(trial.id(name)),
    };
    let older = select("Mountain");
    let fresh = select("Plains");
    let hidden = select("Wastes");
    trial.raw(older.clone(), hidden);
    trial.reject(select("Shock"));
    trial.act(older);
    trial.act(fresh);
    trial.act(Action::FinishMilledSelection);
    for name in ["Mountain", "Plains"] {
        let land = trial.game().object_view(trial.id(name));
        assert_eq!(land.zone, Zone::Battlefield);
        assert_eq!(land.owner, P1);
        assert_eq!(land.controller, P0);
    }
    assert_eq!(
        trial.game().object_view(trial.id("Wastes")).zone,
        Zone::Exile
    );
    assert_eq!(
        trial.game().object_view(trial.id("Swamp")).zone,
        Zone::Exile
    );
}
