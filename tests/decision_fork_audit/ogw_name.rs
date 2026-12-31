use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    restricted_owner(audit);
    const SEARCH: CardRules = spell(&[Instruction::search(SearchSpec {
        filter: SearchFilter::BasicLand,
        maximum: 1,
        reveal: true,
        tapped: true,
        destination: SearchDestination::HandOrBattlefieldIfControlledLandNamed(
            Card::from_catalogue_id(4991),
        ),
    })]);
    for destination in [SearchDestination::Hand, SearchDestination::Battlefield] {
        let mut t = Deal::new(&["Opt", "Wastes"])
            .rules("Opt", &SEARCH)
            .start(audit);
        t.land("Wastes");
        t.resolve("Opt");
        t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
        t.act(Action::FinishSearch);
        let card = t
            .game()
            .observe(P1)
            .search_destination_choice
            .unwrap()
            .cards[0]
            .id;
        t.act(Action::ChooseSearchDestination { destination });
        let found = t.game().object_view(card);
        if destination == SearchDestination::Battlefield {
            assert_eq!(found.zone, Zone::Battlefield);
            assert!(found.tapped);
        } else {
            assert_eq!(found.zone, Zone::Hand);
        }
    }

    const REVEAL: CardRules = spell(&[
        Instruction::may(2),
        Instruction::RevealHandCheckOwnedName {
            name: "Forest",
            skip: 1,
        },
        Instruction::WinGame,
    ]);
    for accept in [true, false] {
        let mut t = Deal::new(&["Opt"]).rules("Opt", &REVEAL).start(audit);
        t.resolve("Opt");
        assert!(t.game().observe(P1).known_hand.is_empty());
        t.act(Action::ChooseOptional { accept });
        assert_eq!(t.game().observe(P1).known_hand.is_empty(), !accept);
        t.act(Action::Pass);
    }
}

fn restricted_owner(audit: &mut Audit) {
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
            &[Instruction::all_targets(
                TargetMove::HandProhibitNameUntilNextTurn,
            )],
        ),
        ..CardRules::EMPTY
    };
    const VICTIM: CardRules = opener(2, 2);
    let mut t = Deal::new(&["Shock"])
        .other(&["Grizzly Bears"])
        .rules("Grizzly Bears", &VICTIM)
        .rules("Shock", &RETURN)
        .start(audit);
    let target = t.id("Grizzly Bears");
    t.cast("Shock", Some(Target::Card(target)));
    t.pass();
    for player in [P0, P1] {
        assert_eq!(
            t.game().observe(player).owner_cast_prohibitions,
            [OwnerCastProhibitionView {
                player: P1,
                name: "Grizzly Bears",
                until_next_turn_of: P0,
            }]
        );
    }
    t.pass();
}
