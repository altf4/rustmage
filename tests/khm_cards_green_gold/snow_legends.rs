use super::*;

#[test]
fn kaldring_casts_its_back_face_and_grants_only_the_selected_snow_card_a_paid_tapped_play() {
    let p = Player::P1;
    let mut g = scenario(p);
    let staff = spawn(&mut g, p, Card::from_catalogue_id(9170), Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 1, 0, 0, 1];
    act(&mut g, Action::AnnounceBack { card: staff });
    pay(&mut g);
    settle(&mut g);
    let view = g.object_view(staff);
    assert_eq!(view.card, Card::from_catalogue_id(9171));
    assert!(view.snow);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let troll = put(&mut g, p, "Icehide Troll", Zone::Graveyard);
    let land = put(&mut g, p, "Snow-Covered Forest", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Snow-Covered Forest", Zone::Graveyard);
    let normal = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let (siege, _rules) = snow_battle();
    let battle = spawn(&mut g, p, siege, Zone::Graveyard);
    act(&mut g, activation(staff, 0));
    for id in [normal, foreign] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for id in [troll, land, battle] {
        let mut branch = g.clone();
        choose_target(&mut branch, Target::Card(id));
        pay(&mut branch);
        assert!(branch.object_view(staff).tapped);
        branch.move_object(staff, Zone::Graveyard);
        settle(&mut branch);
        let perm = branch.observe(p).paid_graveyard_cast_permissions[0];
        assert_eq!(perm.exact_card, Some(branch.object_ref(id)));
        assert!(perm.play_tapped);
        if id == battle {
            // The fixture tests targeting only. Use the real cards for the paid plays.
            continue;
        }
        let object = branch.object_ref(id);
        let play = if id == land {
            Action::PlayGrantedGraveyardLand {
                object,
                permission: perm.id,
                face: CastFace::Normal,
            }
        } else {
            Action::AnnounceGraveyardPaid {
                object,
                permission: perm.id,
                face: CastFace::Normal,
                method: CastMethod::Normal,
                flash_surcharge: false,
            }
        };
        let mut declined = branch.clone();
        declined.finish_cleanup();
        assert!(
            declined
                .observe(p)
                .paid_graveyard_cast_permissions
                .is_empty()
        );
        reject(&mut declined, play.clone());
        if id == troll {
            reject(&mut branch, play.clone());
            branch.state.players[p.index()].mana = [0, 0, 0, 0, 1, 2];
        }
        act(&mut branch, play);
        if id == troll {
            pay(&mut branch);
        }
        settle(&mut branch);
        assert!(branch.on_battlefield(id) && branch.object_view(id).tapped);
        assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
    }
}
