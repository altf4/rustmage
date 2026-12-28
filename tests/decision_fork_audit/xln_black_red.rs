use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    revealed_life_sequence(audit);
    public_library_cast(audit);
    public_exile_partition(audit);
}

fn revealed_life_sequence(audit: &mut Audit) {
    const OFFER: CardRules =
        spell(&[Instruction::RevealTopOpponentMayPayLifeOrHand { count: 3, life: 3 }]);
    let mut trial = Deal::new(&["Opt"])
        .rules("Opt", &OFFER)
        .top(&["Plains", "Hill Giant", "Island", "Shock"])
        .start(audit);
    trial.resolve("Opt");
    assert_eq!(trial.kind(), K::RevealedLibraryLifeChoice);
    let offer = trial.game().observe(P1).revealed_library_life.unwrap();
    let [plains, giant, island] = offer
        .remaining
        .iter()
        .map(|row| row.reference)
        .collect::<Vec<_>>()[..]
    else {
        panic!("three exact public cards")
    };
    trial.act(Action::ChooseEffectObject { object: giant });
    assert_eq!(trial.kind(), K::ResolutionLife);
    assert_eq!(trial.game().actor(), Some(P1));
    trial.act(Action::PayResolutionLife);
    assert_eq!(trial.kind(), K::RevealedLibraryLifeChoice);
    trial.act(Action::ChooseEffectObject { object: island });
    trial.act(Action::DeclineResolutionLife);
    assert_eq!(trial.kind(), K::ResolutionLife);
    trial.act(Action::PayResolutionLife);
    assert_eq!(trial.game().object_view(plains.card).zone, Zone::Exile);
    assert_eq!(trial.game().object_view(giant.card).zone, Zone::Exile);
    assert_eq!(trial.game().object_view(island.card).zone, Zone::Hand);
}

fn public_library_cast(audit: &mut Audit) {
    const OFFER: CardRules = spell(&[
        Instruction::RevealLibraryTopMayCastFreeUpTo(AmountValue::Fixed(2)),
        Instruction::BottomLookedLibraryRandom,
    ]);
    let mut trial = Deal::new(&["Opt"])
        .rules("Opt", &OFFER)
        .top(&["Fae of Wishes", "Mountain", "Shock"])
        .start(audit);
    trial.resolve("Opt");
    assert_eq!(trial.kind(), K::ResolutionCasts);
    let offer = trial.game().observe(P1).library_cast_look.unwrap();
    assert!(offer.public);
    assert_eq!(offer.cards[0].card, named("Fae of Wishes"));
    let object = offer.cards[0].reference;
    trial.act(Action::CastRevealedDuringResolution {
        object,
        face: CastFace::Normal,
    });
    trial.finish_payment();
    assert_eq!(trial.kind(), K::ResolutionCasts);
    trial.act(Action::FinishResolutionCasts);
    trial.pass();
    assert_eq!(
        trial.game().object_view(object.card).zone,
        Zone::Battlefield
    );
}

fn public_exile_partition(audit: &mut Audit) {
    const PILES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                min: 0,
                max: 5,
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
            }),
            &[
                Instruction::ExileTargetCardsRemember,
                Instruction::OpponentPartitionsRememberedExilesForBattlefield,
            ],
        ),
        ..CardRules::EMPTY
    };
    const BODY: CardRules = opener(2, 2);
    let mut trial = Deal::new(&["Opt", "Day of Judgment", "Bear Cub"])
        .other(&["Grizzly Bears"])
        .rules("Opt", &PILES)
        .rules("Bear Cub", &BODY)
        .rules("Grizzly Bears", &BODY)
        .start(audit);
    trial.resolve("Day of Judgment");
    trial.announce("Opt");
    for name in ["Bear Cub", "Grizzly Bears"] {
        trial.act(Action::ChooseTarget {
            target: trial.target(name),
        });
    }
    trial.finish_payment();
    trial.pass();
    assert_eq!(trial.kind(), K::LinkedChoice);
    assert_eq!(trial.game().actor(), Some(P1));
    for (name, pile) in [
        ("Bear Cub", LibraryPile::First),
        ("Grizzly Bears", LibraryPile::Second),
    ] {
        trial.act(Action::AssignLibraryPile {
            object: trial.game().object_ref(trial.id(name)),
            pile,
        });
    }
    assert_eq!(trial.game().actor(), Some(P0));
    trial.act(Action::ChooseLibraryPile {
        pile: LibraryPile::Second,
    });
    assert_eq!(
        trial
            .game()
            .object_view(trial.id("Grizzly Bears"))
            .controller,
        P0
    );
    assert_eq!(
        trial.game().object_view(trial.id("Bear Cub")).zone,
        Zone::Graveyard
    );
}
